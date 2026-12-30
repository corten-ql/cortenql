//! Merges the SDL of many files.
//!
//! The functions here parse the schema files of an application and its modules into one
//! `TypeDefinitionRegistry`. The engine calls them when it builds the schema of a service.
use std::collections::HashMap;
use std::mem::discriminant;
use std::sync::Arc;

use apollo_compiler::ast::{Definition, EnumValueDefinition, FieldDefinition, InputValueDefinition, OperationType};
use apollo_compiler::diagnostic::ToCliReport;
use apollo_compiler::parser::{Parser, SourceMap, SourceSpan};
use apollo_compiler::{Name, Node};
use cortenql_errors::error::{Error, InvalidArgumentError};

use crate::source_location::{line_and_column, SourceLocation};
use crate::type_definition_registry::TypeDefinitionRegistry;

/// Parses files, each with its name and content. Problems are `InvalidArgumentError`s.
///
/// Files with nothing but blank lines and comments are skipped. A second definition of a type, directive or
/// `schema` is a conflict, as are two members of a type with the same name. The registry keeps the
/// definitions in the order of the sources.
pub fn parse_sources<N: AsRef<str>, C: AsRef<str>>(
    sources: impl IntoIterator<Item = (N, C)>,
) -> Result<TypeDefinitionRegistry, Error> {
    let mut files = Files::default();
    for (name, content) in sources {
        let has_no_code = |line: &str| {
            let code = line.split('#').next().unwrap_or_default();
            code.chars().all(|c| " \t,\u{FEFF}".contains(c))
        };
        // A line can also end with a single `\r`.
        if !content.as_ref().split(['\n', '\r']).all(has_no_code) {
            files.read(name.as_ref(), content.as_ref())?;
        }
    }
    files.merge()
}

/// The definitions of all files read so far, in order, with the sources that locate them.
#[derive(Default)]
struct Files {
    sources: SourceMap,
    definitions: Vec<Definition>,
}
impl Files {
    /// Parses one file and keeps its definitions. Only the first syntax error is reported.
    fn read(&mut self, name: &str, sdl: &str) -> Result<(), InvalidArgumentError> {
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
                let message = format!("Invalid SDL at {name}:{line}:{column}: {}", first.error);
                Err(InvalidArgumentError::new(message))
            }
        }
    }
    fn location(&self, span: Option<SourceSpan>) -> Option<SourceLocation> {
        SourceLocation::from_span(span?, &self.sources)
    }

    /// All definitions in one registry. Fails if something is defined twice.
    fn merge(self) -> Result<TypeDefinitionRegistry, Error> {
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
    fn check_members(&self) -> Result<(), InvalidArgumentError> {
        let mut members: HashMap<_, Option<SourceLocation>> = HashMap::new();
        for definition in &self.definitions {
            let name = definition.name().map_or("schema", Name::as_str);
            let (kind, nodes) = members_of(definition);
            for Member { name: member, span } in nodes {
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
fn conflict(what: &str, places: [Option<SourceLocation>; 2]) -> InvalidArgumentError {
    let [first, second] = places.map(|location| match location {
        Some(it) => format!("{}:{}:{}", it.source_name.as_deref().unwrap_or("null"), it.line, it.column),
        None => "null:null:null".into(),
    });
    InvalidArgumentError::new(format!("Conflicting GraphQL {what} supplied by {first} and {second}"))
}

/// Two definitions with the same identity are a conflict, unless they are extensions.
fn identity(definition: &Definition) -> (Option<std::mem::Discriminant<Definition>>, Option<&Name>) {
    let is_type = !definition.is_extension_definition()
        && !definition.is_executable_definition()
        && !matches!(definition, Definition::SchemaDefinition(_) | Definition::DirectiveDefinition(_));
    ((!is_type).then(|| discriminant(definition)), definition.name())
}

struct Member {
    name: String,
    span: Option<SourceSpan>,
}
/// What the members of a definition are called in the error, and the members.
fn members_of(definition: &Definition) -> (&'static str, Vec<Member>) {
    let fields = |all: &[Node<FieldDefinition>]| {
        all.iter().map(|it| Member { name: it.name.to_string(), span: it.location() }).collect()
    };
    let inputs = |all: &[Node<InputValueDefinition>]| {
        all.iter().map(|it| Member { name: it.name.to_string(), span: it.location() }).collect()
    };
    let values = |all: &[Node<EnumValueDefinition>]| {
        all.iter().map(|it| Member { name: it.value.to_string(), span: it.location() }).collect()
    };
    let names = |all: &[Name]| all.iter().map(|it| Member { name: it.to_string(), span: it.location() }).collect();
    let operations = |all: &[Node<(OperationType, Name)>]| {
        let member = |root: &Node<(OperationType, Name)>| {
            let (operation, _) = &**root;
            Member { name: operation.to_string(), span: root.location() }
        };
        all.iter().map(member).collect()
    };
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
