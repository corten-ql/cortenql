//! Merges the SDL of many files.
//!
//! The functions here parse the schema files of an application and its modules into one
//! `TypeDefinitionRegistry`. The engine calls them when it builds the schema of a service.
use std::collections::HashMap;
use std::fmt;
use std::mem::discriminant;
use std::sync::Arc;

use apollo_compiler::ast::{Definition, EnumValueDefinition, FieldDefinition, InputValueDefinition, OperationType};
use apollo_compiler::diagnostic::ToCliReport;
use apollo_compiler::parser::{Parser, SourceMap, SourceSpan};
use apollo_compiler::{Name, Node};
use cortenql_errors::throwable::{CortenQLException, IllegalArgumentException, Throwable};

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
    result.and_then(|()| files.merge()).map_err(without_locations)
}
/// Parses files, each with its name and content. Problems are `IllegalArgumentException`s.
pub fn parse_sources<N: AsRef<str>, C: AsRef<str>>(
    sources: impl IntoIterator<Item = (N, C)>,
) -> Result<TypeDefinitionRegistry, Throwable> {
    parse_sources_with_locations(sources).map_err(without_locations)
}
/// Like [`parse_sources`], but problems are [`SchemaDefinitionException`]s.
///
/// Files with nothing but blank lines and comments are skipped. A second definition of a type, directive or
/// `schema` is a conflict, as are two members of a type with the same name. The registry keeps the
/// definitions in the order of the sources.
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
    files.merge()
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
                Err(SchemaDefinitionException {
                    message: format!("Invalid SDL at {name}:{line}:{column}: {}", first.error),
                    locations: vec![SourceLocation::new(line, column, Some(name.into()))],
                })
            }
        }
    }
    fn location(&self, span: Option<SourceSpan>) -> Option<SourceLocation> {
        SourceLocation::from_span(span?, &self.sources)
    }

    /// All definitions in one registry. Fails if something is defined twice.
    fn merge(self) -> Result<TypeDefinitionRegistry, Throwable> {
        let mut defined: HashMap<_, &Definition> = HashMap::new();
        for definition in self.definitions.iter().filter(|it| !it.is_extension_definition()) {
            if let Some(first) = defined.insert(identity(definition), definition) {
                let name = definition.name().map_or("schema", Name::as_str);
                let places = [first, definition].map(|it| self.location(it.location()));
                return Err(conflict(&format!("definition '{name}'"), places).into());
            }
        }
        self.check_members()?;
        let mut registry = TypeDefinitionRegistry::new();
        registry.add_sources(&self.sources);
        self.definitions.into_iter().try_for_each(|definition| registry.add(definition))?;
        Ok(registry)
    }

    /// A type and its extensions must not have two members with the same name.
    fn check_members(&self) -> Result<(), SchemaDefinitionException> {
        let mut members: HashMap<_, Option<SourceLocation>> = HashMap::new();
        for definition in &self.definitions {
            let name = definition.name().map_or("schema", Name::as_str);
            let (kind, nodes) = members_of(definition);
            for (member, span) in nodes {
                let location = self.location(span);
                if let Some(previous) = members.insert((kind, name, member.clone()), location.clone()) {
                    return Err(conflict(&format!("member '{name}.{member}'"), [previous, location]));
                }
            }
        }
        Ok(())
    }
}

/// The error for `what` being defined in two `places`.
fn conflict(what: &str, places: [Option<SourceLocation>; 2]) -> SchemaDefinitionException {
    let [first, second] = places.each_ref().map(|location| match location {
        Some(it) => format!("{}:{}:{}", it.source_name.as_deref().unwrap_or("null"), it.line, it.column),
        None => "null:null:null".into(),
    });
    let message = format!("Conflicting GraphQL {what} supplied by {first} and {second}");
    SchemaDefinitionException { message, locations: places.into_iter().flatten().collect() }
}

/// Two definitions with the same identity are a conflict, unless they are extensions.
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
