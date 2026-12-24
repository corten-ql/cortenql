//! Parsed but unassembled SDL, the counterpart of graphql-java's `TypeDefinitionRegistry`
//! together with Viaduct's `TypeDefinitionRegistryExtensions.kt`.
//!
//! Definitions and extensions stay separate here. Scope filtering needs to know which
//! extension contributed a member.
use std::path::Path;
use std::sync::{Arc, LazyLock};

use apollo_compiler::ast::{
    Definition, DirectiveDefinition, Document, ObjectTypeExtension, ScalarTypeDefinition, SchemaDefinition,
    SchemaExtension,
};
use apollo_compiler::collections::IndexMap;
use apollo_compiler::parser::{Parser, SourceMap, SourceSpan};
use apollo_compiler::{Name, Node};
use cortenql_errors::throwable::Throwable;

use crate::graphql_schema::SchemaProblem;
use crate::source_location::{at, SourceLocation};

/// The scalars every registry knows without a definition.
pub const GRAPHQL_SPECIFICATION_SCALARS: [&str; 5] = ["Int", "Float", "String", "Boolean", "ID"];

/// Definitions for [`GRAPHQL_SPECIFICATION_SCALARS`], returned for a scalar that a registry does not define.
static SPECIFICATION_SCALAR_DEFINITIONS: LazyLock<Vec<Definition>> = LazyLock::new(|| {
    GRAPHQL_SPECIFICATION_SCALARS
        .iter()
        .map(|name| {
            Definition::ScalarTypeDefinition(Node::new(ScalarTypeDefinition {
                description: None,
                name: Name::new_unchecked(name),
                directives: Default::default(),
            }))
        })
        .collect()
});

/// The definitions of a schema as written: one base definition per type, and the extensions of each type
/// kept apart from it.
///
/// It can be built up from several sources, edited, and printed again. Nothing is checked beyond duplicate
/// definitions; `GraphQLSchema::make_unexecutable_schema` assembles and validates it.
#[derive(Clone, Default)]
pub struct TypeDefinitionRegistry {
    sources: SourceMap,
    schema_definition: Option<Node<SchemaDefinition>>,
    schema_extensions: Vec<Node<SchemaExtension>>,
    directive_definitions: IndexMap<Name, Node<DirectiveDefinition>>,
    types: IndexMap<Name, Definition>,
    extensions: IndexMap<Name, Vec<Definition>>,
}

impl TypeDefinitionRegistry {
    /// An empty registry. The five scalars of the specification are known to it from the start.
    pub fn new() -> Self {
        Self::default()
    }

    /// A registry with the definitions of `sdl`. `source_name` is reported in source locations.
    ///
    /// Fails with a `SchemaProblem` when the text is not valid SDL or defines something twice.
    pub fn parse(sdl: &str, source_name: impl AsRef<Path>) -> Result<Self, Throwable> {
        let mut registry = Self::new();
        registry.parse_more(sdl, source_name)?;
        Ok(registry)
    }

    /// Parses several files into one registry, like graphql-java's `MultiSourceReader`.
    ///
    /// Each definition keeps the path of its file as source name. Fails when a file cannot be read, and as
    /// [`Self::parse_more`] does.
    pub fn parse_files<P: AsRef<Path>>(paths: &[P]) -> Result<Self, Throwable> {
        let mut registry = Self::new();
        for path in paths {
            let path = path.as_ref();
            let sdl = std::fs::read_to_string(path).map_err(Throwable::from_error)?;
            registry.parse_more(&sdl, path)?;
        }
        Ok(registry)
    }

    /// Parses `sdl` and adds its definitions to this registry. Text that is blank or only has comments adds nothing.
    ///
    /// `source_name` is reported in source locations. Fails with a `SchemaProblem` when the text does not parse
    /// or a definition cannot be added, see [`Self::add`]. Definitions before the failing one stay added.
    pub fn parse_more(&mut self, sdl: &str, source_name: impl AsRef<Path>) -> Result<(), Throwable> {
        let is_ignored = |line: &str| line.trim().is_empty() || line.trim_start().starts_with('#');
        // A line can also end with a single `\r`.
        if sdl.trim_start_matches('\u{FEFF}').split(['\n', '\r']).all(is_ignored) {
            return Ok(());
        }
        let document =
            Parser::new().parse_ast(sdl, source_name).map_err(|e| SchemaProblem::new(e.errors.to_string()))?;
        self.add_sources(&document.sources);
        document.definitions.into_iter().try_for_each(|definition| self.add(definition))
    }

    /// Makes the locations of definitions taken from another registry resolvable here.
    pub fn add_sources(&mut self, sources: &SourceMap) {
        Arc::make_mut(&mut self.sources).extend(sources.iter().map(|(id, file)| (*id, file.clone())));
    }

    /// Adds one definition or extension. Defining the same thing twice is an error.
    ///
    /// Fails with a `SchemaProblem` for a second `schema` definition, a second definition of a directive or
    /// type name, and for an operation or fragment. Any number of extensions may be added, also before the
    /// type they extend.
    pub fn add(&mut self, definition: Definition) -> Result<(), Throwable> {
        let place = at(definition.location(), &self.sources);
        let redefined = |what: &str, existing| {
            let existing = match at(existing, &self.sources) {
                existing if existing.is_empty() => existing,
                existing => format!(", which is already defined{existing}"),
            };
            Err(SchemaProblem::new(format!("tried to redefine existing {what}{place}{existing}")).into())
        };
        match definition {
            Definition::OperationDefinition(_) | Definition::FragmentDefinition(_) => Err(SchemaProblem::new(format!(
                "The schema definition text contains a non schema definition language (SDL) element{place}"
            ))
            .into()),
            Definition::SchemaDefinition(node) => {
                if let Some(existing) = &self.schema_definition {
                    return redefined("schema definition", existing.location());
                }
                self.schema_definition = Some(node);
                Ok(())
            }
            Definition::SchemaExtension(node) => {
                self.schema_extensions.push(node);
                Ok(())
            }
            Definition::DirectiveDefinition(node) => {
                if let Some(existing) = self.directive_definitions.get(&node.name) {
                    return redefined(&format!("directive '{}'", node.name), existing.location());
                }
                self.directive_definitions.insert(node.name.clone(), node);
                Ok(())
            }
            definition => {
                let name = definition.name().expect("type definitions are named").clone();
                let is_scalar =
                    matches!(definition, Definition::ScalarTypeDefinition(_) | Definition::ScalarTypeExtension(_));
                // Without this, the definition would be left out when the schema is built, without a message.
                if !is_scalar && GRAPHQL_SPECIFICATION_SCALARS.contains(&name.as_str()) {
                    let message = format!("{name} is a scalar of GraphQL, so no other type can have this name{place}");
                    return Err(SchemaProblem::new(message).into());
                }
                if definition.is_extension_definition() {
                    self.extensions.entry(name).or_default().push(definition);
                } else if let Some(existing) = self.types.get(&name) {
                    return redefined(&format!("'{name}' type"), existing.location());
                } else {
                    self.types.insert(name, definition);
                }
                Ok(())
            }
        }
    }

    /// The source files of all definitions, for resolving their locations.
    pub fn sources(&self) -> &SourceMap {
        &self.sources
    }

    /// The line and column of `span` within the sources of this registry. `None` when there is no span or its
    /// file is unknown here.
    pub fn source_location(&self, span: Option<SourceSpan>) -> Option<SourceLocation> {
        SourceLocation::from_span(span?, &self.sources)
    }

    /// The `schema { ... }` definition, if one was given.
    pub fn schema_definition(&self) -> Option<&Node<SchemaDefinition>> {
        self.schema_definition.as_ref()
    }

    /// The `extend schema` definitions, in source order.
    pub fn schema_extensions(&self) -> &[Node<SchemaExtension>] {
        &self.schema_extensions
    }

    /// The definition of the directive called `name`, without the `@`.
    pub fn directive_definition(&self, name: &str) -> Option<&Node<DirectiveDefinition>> {
        self.directive_definitions.get(name)
    }

    /// The directive definitions, in the order they were added.
    pub fn directive_definitions(&self) -> impl Iterator<Item = &Node<DirectiveDefinition>> {
        self.directive_definitions.values()
    }

    /// The base definition of a type, without its extensions.
    pub fn get_type(&self, name: &str) -> Option<&Definition> {
        let standard = || SPECIFICATION_SCALAR_DEFINITIONS.iter().find(|d| d.name().is_some_and(|n| n == name));
        self.types.get(name).or_else(standard)
    }

    /// The extensions of a type, in source order.
    pub fn type_extensions(&self, name: &str) -> &[Definition] {
        self.extensions.get(name).map_or(&[], Vec::as_slice)
    }

    /// The `extend type` definitions of the object type `name`, in source order.
    pub fn object_type_extensions<'a>(&'a self, name: &str) -> impl Iterator<Item = &'a Node<ObjectTypeExtension>> {
        self.type_extensions(name).iter().filter_map(Definition::as_object_type_extension)
    }

    /// All type definitions: types first, then scalars, including the ones from the specification.
    pub fn type_definitions(&self) -> Vec<&Definition> {
        let is_scalar = |d: &&Definition| d.as_scalar_type_definition().is_some();
        let types = self.types.values().filter(|d| !is_scalar(d));
        let standard = SPECIFICATION_SCALAR_DEFINITIONS
            .iter()
            .filter(|d| !self.types.contains_key(d.name().expect("scalars are named")));
        types.chain(standard).chain(self.types.values().filter(is_scalar)).collect()
    }

    /// All extensions, grouped by kind.
    pub fn extension_definitions(&self) -> Vec<Definition> {
        let kind = |d: &Definition| match d {
            Definition::ScalarTypeExtension(_) => 0,
            Definition::ObjectTypeExtension(_) => 1,
            Definition::InterfaceTypeExtension(_) => 2,
            Definition::UnionTypeExtension(_) => 3,
            Definition::EnumTypeExtension(_) => 4,
            _ => 5,
        };
        let mut types: Vec<Definition> = self.extensions.values().flatten().cloned().collect();
        types.sort_by_key(kind);
        self.schema_extensions.iter().cloned().map(Definition::SchemaExtension).chain(types).collect()
    }

    /// Renders the registry as SDL.
    pub fn to_sdl(&self) -> String {
        self.to_sdl_filtered(|_| true, |_| true)
    }

    /// Like [`Self::to_sdl`], with only the types and directive definitions the predicates accept.
    pub fn to_sdl_filtered(
        &self,
        type_predicate: impl Fn(&Definition) -> bool,
        directive_predicate: impl Fn(&DirectiveDefinition) -> bool,
    ) -> String {
        let schema = self.schema_definition.iter().cloned().map(Definition::SchemaDefinition);
        let directives = self
            .directive_definitions
            .values()
            .filter(|d| directive_predicate(d))
            .cloned()
            .map(Definition::DirectiveDefinition);
        let types = self.type_definitions().into_iter().filter(|d| type_predicate(d)).cloned();
        let definitions = schema.chain(directives).chain(types).chain(self.extension_definitions());
        definitions.map(|d| format!("{}\n\n", d.to_string().trim_end())).collect()
    }

    /// Base definitions before extensions, so that members keep graphql-java's order.
    pub(crate) fn to_document(&self) -> Document {
        let mut document = Document::new();
        document.sources = self.sources.clone();
        let definitions = &mut document.definitions;
        definitions.extend(self.schema_definition.iter().cloned().map(Definition::SchemaDefinition));
        definitions.extend(self.directive_definitions.values().cloned().map(Definition::DirectiveDefinition));
        definitions.extend(self.types.values().cloned());
        definitions.extend(self.extension_definitions());
        document
    }

    /// The base definitions by name, for editing in place. Specification scalars are not in this map.
    pub(crate) fn types_mut(&mut self) -> &mut IndexMap<Name, Definition> {
        &mut self.types
    }

    /// The extensions by type name, for editing in place.
    pub(crate) fn extensions_mut(&mut self) -> &mut IndexMap<Name, Vec<Definition>> {
        &mut self.extensions
    }

    /// The directive definitions, for editing in place.
    pub(crate) fn directive_definitions_mut(&mut self) -> impl Iterator<Item = &mut Node<DirectiveDefinition>> {
        self.directive_definitions.values_mut()
    }

    /// Unwires root operations whose type is gone.
    pub(crate) fn retain_root_types(&mut self, keep: impl Fn(&Name) -> bool) {
        if let Some(schema) = &mut self.schema_definition {
            schema.make_mut().root_operations.retain(|op| keep(&op.1));
        }
        for extension in &mut self.schema_extensions {
            extension.make_mut().root_operations.retain(|op| keep(&op.1));
        }
    }
}
