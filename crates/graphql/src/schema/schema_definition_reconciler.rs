//! Merges the SDL of many files, where generated files may repeat definitions.
//!
//! The functions here parse the schema files of an application, its modules and its plugins into one
//! `TypeDefinitionRegistry`. They use `schema_provenance` to tell generated files from written ones and
//! to name the plugin at fault. The engine calls them when it builds the schema of a service.
use std::collections::HashMap;
use std::fmt;
use std::mem::discriminant;
use std::sync::Arc;

use apollo_compiler::ast::{
    Definition, DirectiveList, EnumValueDefinition, FieldDefinition, InputValueDefinition, OperationType, Value,
};
use apollo_compiler::diagnostic::ToCliReport;
use apollo_compiler::parser::{Parser, SourceMap, SourceSpan};
use apollo_compiler::{Name, Node};
use cortenql_errors::throwable::{CortenQLException, IllegalArgumentException, Throwable};

use crate::default_schema_factory::is_default_scalar;
use crate::schema::schema_provenance::SchemaProvenance;
use crate::source_location::{line_and_column, SourceLocation};
use crate::type_definition_registry::TypeDefinitionRegistry;

/// A conflict or a syntax error, with the places in question.
#[derive(Debug, Clone)]
pub struct SchemaDefinitionException {
    /// What is wrong. This is what `Display` prints.
    message: String,
    /// The places of the definitions in conflict, or of the syntax error. Places without a known location are
    /// left out.
    pub locations: Vec<SourceLocation>,
}
impl fmt::Display for SchemaDefinitionException {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}
impl std::error::Error for SchemaDefinitionException {}
impl CortenQLException for SchemaDefinitionException {}

/// Parses one file without a name. Problems are `IllegalArgumentException`s.
///
/// Fails for a syntax error, for two definitions of the same thing and for two members of a type with the
/// same name.
pub fn parse(sdl: &str) -> Result<TypeDefinitionRegistry, Throwable> {
    let mut files = Files::default();
    let result = files.read("null", sdl).map_err(Throwable::from);
    result.and_then(|()| files.reconcile()).map_err(without_locations)
}
/// Parses files, each with its name and content. Problems are `IllegalArgumentException`s.
pub fn parse_sources<N: AsRef<str>, C: AsRef<str>>(
    sources: impl IntoIterator<Item = (N, C)>,
) -> Result<TypeDefinitionRegistry, Throwable> {
    parse_sources_with_locations(sources).map_err(without_locations)
}
/// Like [`parse_sources`], but problems are [`SchemaDefinitionException`]s.
///
/// Files with nothing but blank lines and comments are skipped. A definition from a generated file is
/// dropped when an equal one exists, see [`semantically_equal`]; a plugin scalar only when the same plugin
/// supplied both. Any other second definition of a type, directive or `schema` is a conflict, as are two
/// members of a type with the same name. The registry keeps the definitions in the order of the sources.
/// The message blames the plugins involved when a file of theirs takes part in the problem.
pub fn parse_sources_with_locations<N: AsRef<str>, C: AsRef<str>>(
    sources: impl IntoIterator<Item = (N, C)>,
) -> Result<TypeDefinitionRegistry, Throwable> {
    let mut files = Files::default();
    for (name, content) in sources {
        let has_no_code = |line: &str| {
            let code = line.split('#').next().unwrap_or_default();
            code.chars().all(|c| " \t,\r\u{FEFF}".contains(c))
        };
        if !content.as_ref().lines().all(has_no_code) {
            files.read(name.as_ref(), content.as_ref())?;
        }
    }
    files.reconcile()
}
/// Turns a [`SchemaDefinitionException`] into an `IllegalArgumentException` with the same message.
fn without_locations(error: Throwable) -> Throwable {
    match error.downcast_ref::<SchemaDefinitionException>() {
        Some(error) => IllegalArgumentException::new(error.message.clone()).into(),
        None => error,
    }
}

/// The definitions of all files read so far, in order, with the sources that locate them.
#[derive(Default)]
struct Files {
    sources: SourceMap,
    definitions: Vec<Definition>,
}
impl Files {
    /// Parses one file and keeps its definitions. Only the first syntax error is reported.
    fn read(&mut self, name: &str, sdl: &str) -> Result<(), SchemaDefinitionException> {
        match Parser::new().parse_ast(sdl, name) {
            Ok(document) => {
                let sources = document.sources.iter().map(|(id, file)| (*id, file.clone()));
                Arc::make_mut(&mut self.sources).extend(sources);
                self.definitions.extend(document.definitions);
                Ok(())
            }
            Err(failure) => {
                let first = failure.errors.iter().next().expect("a failure has an error");
                let position = first.error.location().and_then(|span| line_and_column(span, first.sources));
                let (line, column) = position.unwrap_or((-1, -1));
                let message = format!("at {name}:{line}:{column}: {}", first.error);
                Err(SchemaDefinitionException {
                    message: match SchemaProvenance::supplying_plugin_of(Some(name)) {
                        None => format!("Invalid developer SDL {message}"),
                        Some(plugin) => SchemaProvenance::plugin_error(&[plugin], &message),
                    },
                    locations: vec![SourceLocation::new(line, column, Some(name.into()))],
                })
            }
        }
    }
    fn location(&self, span: Option<SourceSpan>) -> Option<SourceLocation> {
        SourceLocation::from_span(span?, &self.sources)
    }

    /// Leaves out generated definitions that are repeated. What developers wrote has priority.
    fn reconcile(self) -> Result<TypeDefinitionRegistry, Throwable> {
        let mut claims: Vec<Claim> = self.definitions.iter().enumerate().map(|it| self.claim(it)).collect();
        claims.sort_by_cached_key(|claim| {
            let place = claim.location.clone().map(|it| (it.source_name, it.line, it.column));
            (claim.is_generated, place)
        });
        let mut accepted: Vec<&Claim> = vec![];
        let mut by_identity: HashMap<_, Vec<&Claim>> = HashMap::new();
        for claim in &claims {
            let existing = by_identity.entry(identity(claim.definition)).or_default();
            if claim.is_generated {
                let identical = existing.iter().find(|it| semantically_equal(it.definition, claim.definition));
                let needs_same_plugin =
                    matches!(claim.definition, Definition::ScalarTypeDefinition(it) if !is_default_scalar(&it.name));
                if identical.is_some_and(|it| !needs_same_plugin || it.plugin == claim.plugin) {
                    continue;
                }
            }
            if !claim.definition.is_extension_definition() && !existing.is_empty() {
                let places = existing.iter().chain([&claim]).map(|it| it.location.clone()).collect();
                let name = claim.definition.name().map_or("schema", Name::as_str);
                return Err(conflict(&format!("definition '{name}'"), places).into());
            }
            accepted.push(claim);
            existing.push(claim);
        }
        accepted.sort_by_key(|claim| claim.index);
        self.check_members(&accepted)?;
        let mut registry = TypeDefinitionRegistry::new();
        registry.add_sources(&self.sources);
        accepted.iter().try_for_each(|claim| registry.add(claim.definition.clone()))?;
        Ok(registry)
    }
    fn claim<'a>(&self, (index, definition): (usize, &'a Definition)) -> Claim<'a> {
        let location = self.location(definition.location());
        let source_name = location.as_ref().and_then(|it| it.source_name.as_deref());
        let provenance = SchemaProvenance::parse(source_name);
        Claim {
            index,
            definition,
            is_generated: provenance.as_ref().is_some_and(|it| it.generator.is_some()),
            plugin: provenance.and_then(|it| it.supplying_plugin().map(Into::into)),
            location,
        }
    }

    /// A type and its extensions must not have two members with the same name.
    fn check_members(&self, claims: &[&Claim]) -> Result<(), SchemaDefinitionException> {
        let mut members: HashMap<_, Option<SourceLocation>> = HashMap::new();
        for claim in claims {
            let name = claim.definition.name().map_or("schema", Name::as_str);
            let (kind, nodes) = members_of(claim.definition);
            for (member, span) in nodes {
                let location = self.location(span);
                if let Some(previous) = members.insert((kind, name, member.clone()), location.clone()) {
                    return Err(conflict(&format!("member '{name}.{member}'"), vec![previous, location]));
                }
            }
        }
        Ok(())
    }
}

/// One definition with what decides whether it is kept: its position, its place and who supplied it.
struct Claim<'a> {
    index: usize,
    definition: &'a Definition,
    is_generated: bool,
    plugin: Option<String>,
    location: Option<SourceLocation>,
}

/// The error for `what` being supplied in several `places`, blaming the plugins among them if there are any.
fn conflict(what: &str, places: Vec<Option<SourceLocation>>) -> SchemaDefinitionException {
    let show = |location: &Option<SourceLocation>| match location {
        Some(it) => format!("{}:{}:{}", it.source_name.as_deref().unwrap_or("null"), it.line, it.column),
        None => "null:null:null".into(),
    };
    let claims: Vec<_> = places.iter().map(show).collect();
    let message = format!("Conflicting GraphQL {what} supplied by {}", claims.join(" and "));
    let locations: Vec<_> = places.into_iter().flatten().collect();
    let plugins = locations.iter().filter_map(|it| SchemaProvenance::supplying_plugin_of(it.source_name.as_deref()));
    let plugins: Vec<_> = plugins.collect();
    let message = if plugins.is_empty() { message } else { SchemaProvenance::plugin_error(&plugins, &message) };
    SchemaDefinitionException { message, locations }
}

/// Two definitions with the same identity need to be the same, unless they are extensions.
fn identity(definition: &Definition) -> (Option<std::mem::Discriminant<Definition>>, Option<&Name>) {
    let is_type = !definition.is_extension_definition()
        && !definition.is_executable_definition()
        && !matches!(definition, Definition::SchemaDefinition(_) | Definition::DirectiveDefinition(_));
    ((!is_type).then(|| discriminant(definition)), definition.name())
}

type Members = Vec<(String, Option<SourceSpan>)>;
fn members_of(definition: &Definition) -> (&'static str, Members) {
    let fields = |all: &[Node<FieldDefinition>]| all.iter().map(|it| (it.name.to_string(), it.location())).collect();
    let inputs =
        |all: &[Node<InputValueDefinition>]| all.iter().map(|it| (it.name.to_string(), it.location())).collect();
    let values =
        |all: &[Node<EnumValueDefinition>]| all.iter().map(|it| (it.value.to_string(), it.location())).collect();
    let names = |all: &[Name]| all.iter().map(|it| (it.to_string(), it.location())).collect();
    let operations =
        |all: &[Node<(OperationType, Name)>]| all.iter().map(|it| (it.0.to_string(), it.location())).collect();
    match definition {
        Definition::ObjectTypeDefinition(it) => ("object-field", fields(&it.fields)),
        Definition::ObjectTypeExtension(it) => ("object-field", fields(&it.fields)),
        Definition::InterfaceTypeDefinition(it) => ("interface-field", fields(&it.fields)),
        Definition::InterfaceTypeExtension(it) => ("interface-field", fields(&it.fields)),
        Definition::InputObjectTypeDefinition(it) => ("input-field", inputs(&it.fields)),
        Definition::InputObjectTypeExtension(it) => ("input-field", inputs(&it.fields)),
        Definition::EnumTypeDefinition(it) => ("enum-value", values(&it.values)),
        Definition::EnumTypeExtension(it) => ("enum-value", values(&it.values)),
        Definition::UnionTypeDefinition(it) => ("union-member", names(&it.members)),
        Definition::UnionTypeExtension(it) => ("union-member", names(&it.members)),
        Definition::SchemaDefinition(it) => ("schema-operation", operations(&it.root_operations)),
        Definition::SchemaExtension(it) => ("schema-operation", operations(&it.root_operations)),
        _ => ("", vec![]),
    }
}

/// Whether the definitions are the same apart from the order of fields, arguments, interfaces, root
/// operations and directive locations. The order of list items, directives, enum values and union
/// members counts.
pub fn semantically_equal(left: &Definition, right: &Definition) -> bool {
    left == right || normalized(left) == normalized(right)
}

/// The definition with everything sorted whose order does not matter.
fn normalized(definition: &Definition) -> Definition {
    let mut definition = definition.clone();
    macro_rules! sort {
        (output $it:ident) => {{
            let it = $it.make_mut();
            sort_directives(&mut it.directives);
            it.implements_interfaces.sort();
            it.fields.iter_mut().for_each(|field| {
                let field = field.make_mut();
                sort_directives(&mut field.directives);
                sort_inputs(&mut field.arguments);
            });
            it.fields.sort_by_cached_key(ToString::to_string);
        }};
        (input $it:ident) => {{
            let it = $it.make_mut();
            sort_directives(&mut it.directives);
            sort_inputs(&mut it.fields);
        }};
        (enumeration $it:ident) => {{
            let it = $it.make_mut();
            sort_directives(&mut it.directives);
            it.values.iter_mut().for_each(|value| sort_directives(&mut value.make_mut().directives));
        }};
        (schema $it:ident) => {{
            let it = $it.make_mut();
            sort_directives(&mut it.directives);
            it.root_operations.sort_by_cached_key(|it| (it.0.to_string(), it.1.clone()));
        }};
    }
    match &mut definition {
        Definition::ObjectTypeDefinition(it) => sort!(output it),
        Definition::ObjectTypeExtension(it) => sort!(output it),
        Definition::InterfaceTypeDefinition(it) => sort!(output it),
        Definition::InterfaceTypeExtension(it) => sort!(output it),
        Definition::InputObjectTypeDefinition(it) => sort!(input it),
        Definition::InputObjectTypeExtension(it) => sort!(input it),
        Definition::EnumTypeDefinition(it) => sort!(enumeration it),
        Definition::EnumTypeExtension(it) => sort!(enumeration it),
        Definition::SchemaDefinition(it) => sort!(schema it),
        Definition::SchemaExtension(it) => sort!(schema it),
        Definition::UnionTypeDefinition(it) => sort_directives(&mut it.make_mut().directives),
        Definition::UnionTypeExtension(it) => sort_directives(&mut it.make_mut().directives),
        Definition::ScalarTypeDefinition(it) => sort_directives(&mut it.make_mut().directives),
        Definition::ScalarTypeExtension(it) => sort_directives(&mut it.make_mut().directives),
        Definition::DirectiveDefinition(it) => {
            let it = it.make_mut();
            it.locations.sort_by_cached_key(ToString::to_string);
            sort_inputs(&mut it.arguments);
        }
        Definition::OperationDefinition(_) | Definition::FragmentDefinition(_) => {}
    }
    definition
}
fn sort_inputs(inputs: &mut [Node<InputValueDefinition>]) {
    for input in inputs.iter_mut() {
        let input = input.make_mut();
        sort_directives(&mut input.directives);
        input.default_value.iter_mut().for_each(sort_value);
    }
    inputs.sort_by_cached_key(ToString::to_string);
}
/// The order of the directives themselves counts, but not that of their arguments.
fn sort_directives(directives: &mut DirectiveList) {
    for directive in directives.iter_mut() {
        let directive = directive.make_mut();
        directive.arguments.iter_mut().for_each(|argument| sort_value(&mut argument.make_mut().value));
        directive.arguments.sort_by_cached_key(|it| (it.name.clone(), it.value.to_string()));
    }
}
fn sort_value(value: &mut Node<Value>) {
    match value.make_mut() {
        Value::List(items) => items.iter_mut().for_each(sort_value),
        Value::Object(fields) => {
            fields.iter_mut().for_each(|(_, value)| sort_value(value));
            fields.sort_by_cached_key(|(name, value)| (name.clone(), value.to_string()));
        }
        _ => {}
    }
}
