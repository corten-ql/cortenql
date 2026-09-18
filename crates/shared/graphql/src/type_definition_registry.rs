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
use vd_shared_errors::throwable::Throwable;

use crate::graph_ql_schema::SchemaProblem;
use crate::source_location::SourceLocation;

/// The scalars every registry knows without a definition.
pub const GRAPHQL_SPECIFICATION_SCALARS: [&str; 5] = ["Int", "Float", "String", "Boolean", "ID"];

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
    pub fn new() -> Self {
        Self::default()
    }

    /// Kotlin: `SchemaParser().parse(sdl)`. `source_name` is reported in source locations.
    pub fn parse(sdl: &str, source_name: impl AsRef<Path>) -> Result<Self, Throwable> {
        let mut registry = Self::new();
        registry.parse_more(sdl, source_name)?;
        Ok(registry)
    }

    /// Parses several files into one registry, like graphql-java's `MultiSourceReader`.
    pub fn parse_files<P: AsRef<Path>>(paths: &[P]) -> Result<Self, Throwable> {
        let mut registry = Self::new();
        for path in paths {
            let path = path.as_ref();
            let sdl = std::fs::read_to_string(path).map_err(Throwable::from_error)?;
            registry.parse_more(&sdl, path)?;
        }
        Ok(registry)
    }

    pub fn parse_more(&mut self, sdl: &str, source_name: impl AsRef<Path>) -> Result<(), Throwable> {
        if sdl.trim().is_empty() {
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
    pub fn add(&mut self, definition: Definition) -> Result<(), Throwable> {
        let redefined = |what: &str| Err(SchemaProblem::new(format!("tried to redefine existing {what}")).into());
        match definition {
            Definition::OperationDefinition(_) | Definition::FragmentDefinition(_) => Err(SchemaProblem::new(
                "The schema definition text contains a non schema definition language (SDL) element",
            )
            .into()),
            Definition::SchemaDefinition(_) if self.schema_definition.is_some() => redefined("schema definition"),
            Definition::SchemaDefinition(node) => {
                self.schema_definition = Some(node);
                Ok(())
            }
            Definition::SchemaExtension(node) => {
                self.schema_extensions.push(node);
                Ok(())
            }
            Definition::DirectiveDefinition(node) => {
                if self.directive_definitions.contains_key(&node.name) {
                    return redefined(&format!("directive '{}'", node.name));
                }
                self.directive_definitions.insert(node.name.clone(), node);
                Ok(())
            }
            definition => {
                let name = definition.name().expect("type definitions are named").clone();
                if definition.is_extension_definition() {
                    self.extensions.entry(name).or_default().push(definition);
                } else if self.types.contains_key(&name) {
                    return redefined(&format!("'{name}' type"));
                } else {
                    self.types.insert(name, definition);
                }
                Ok(())
            }
        }
    }

    pub fn sources(&self) -> &SourceMap {
        &self.sources
    }

    pub fn source_location(&self, span: Option<SourceSpan>) -> Option<SourceLocation> {
        SourceLocation::from_span(span?, &self.sources)
    }

    pub fn schema_definition(&self) -> Option<&Node<SchemaDefinition>> {
        self.schema_definition.as_ref()
    }

    pub fn schema_extensions(&self) -> &[Node<SchemaExtension>] {
        &self.schema_extensions
    }

    pub fn directive_definition(&self, name: &str) -> Option<&Node<DirectiveDefinition>> {
        self.directive_definitions.get(name)
    }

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

    pub(crate) fn retain_directive_definitions(&mut self, keep: impl Fn(&DirectiveDefinition) -> bool) {
        self.directive_definitions.retain(|_, d| keep(d));
    }

    pub(crate) fn types_mut(&mut self) -> &mut IndexMap<Name, Definition> {
        &mut self.types
    }

    pub(crate) fn extensions_mut(&mut self) -> &mut IndexMap<Name, Vec<Definition>> {
        &mut self.extensions
    }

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
