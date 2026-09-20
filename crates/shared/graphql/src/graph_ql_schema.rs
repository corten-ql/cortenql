//! An assembled and valid schema, the counterpart of graphql-java's `GraphQLSchema`.
use std::fmt;
use std::ops::Deref;
use std::sync::{Arc, LazyLock};

use apollo_compiler::ast::{Definition, EnumValueDefinition, FieldDefinition, InputValueDefinition};
use apollo_compiler::collections::{IndexMap, IndexSet};
use apollo_compiler::schema::{Component, ComponentName, ExtendedType};
use apollo_compiler::validation::Valid;
use apollo_compiler::{Name, Node, Schema};
use vd_shared_errors::throwable::{Throwable, ViaductException};

use crate::type_definition_registry::TypeDefinitionRegistry;

/// SDL that does not parse or does not form a valid schema.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SchemaProblem(String);
impl SchemaProblem {
    pub fn new(message: impl Into<String>) -> Self {
        Self(message.into())
    }
}
impl fmt::Display for SchemaProblem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}
impl std::error::Error for SchemaProblem {}
impl ViaductException for SchemaProblem {}

/// Directives graphql-java puts in every schema and `apollo-compiler` does not.
static GRAPHQL_JAVA_DIRECTIVES: LazyLock<TypeDefinitionRegistry> = LazyLock::new(|| {
    let sdl = r#"
        "This directive allows results to be deferred during execution"
        directive @defer(
          "Deferred behaviour is controlled by this argument"
          if: Boolean! = true
          "A unique label that represents the fragment being deferred"
          label: String
        ) on FRAGMENT_SPREAD | INLINE_FRAGMENT

        "This directive disables error propagation when a non nullable field returns null for the given operation."
        directive @experimental_disableErrorPropagation on QUERY | MUTATION | SUBSCRIPTION

        "Indicates an Input Object is a OneOf Input Object."
        directive @oneOf on INPUT_OBJECT
    "#;
    TypeDefinitionRegistry::parse(sdl, "graphql-java-directives.graphqls").expect("the built-in directives parse")
});

/// The assembled schema plus the definitions it was made from. Cheap to clone.
/// Dereferences to the [`Schema`] of `apollo-compiler`, where extensions are folded in.
#[derive(Clone)]
pub struct GraphQLSchema {
    registry: Arc<TypeDefinitionRegistry>,
    schema: Arc<Valid<Schema>>,
}

impl GraphQLSchema {
    /// Kotlin: `UnExecutableSchemaGenerator.makeUnExecutableSchema(registry)`.
    pub fn make_unexecutable_schema(mut registry: TypeDefinitionRegistry) -> Result<Self, Throwable> {
        registry.add_sources(GRAPHQL_JAVA_DIRECTIVES.sources());
        for directive in GRAPHQL_JAVA_DIRECTIVES.directive_definitions() {
            if registry.directive_definition(&directive.name).is_none() {
                registry.add(Definition::DirectiveDefinition(directive.clone()))?;
            }
        }
        let schema = Schema::builder()
            .ignore_builtin_redefinitions()
            .add_ast(&registry.to_document())
            .build()
            .map_err(|e| SchemaProblem::new(e.errors.to_string()))?
            .validate()
            .map_err(|e| SchemaProblem::new(e.errors.to_string()))?;
        Ok(Self { registry: Arc::new(registry), schema: Arc::new(schema) })
    }

    /// Parses and assembles a self-contained schema.
    pub fn parse(sdl: &str, source_name: &str) -> Result<Self, Throwable> {
        Self::make_unexecutable_schema(TypeDefinitionRegistry::parse(sdl, source_name)?)
    }

    /// The definitions and extensions this schema was assembled from.
    pub fn registry(&self) -> &TypeDefinitionRegistry {
        &self.registry
    }

    pub fn valid_schema(&self) -> &Valid<Schema> {
        &self.schema
    }

    /// Whether both handles point to the same schema.
    pub fn same(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.schema, &other.schema)
    }

    /// The same for all handles to one schema.
    pub fn address(&self) -> usize {
        Arc::as_ptr(&self.schema).addr()
    }
}

impl Deref for GraphQLSchema {
    type Target = Schema;
    fn deref(&self) -> &Schema {
        &self.schema
    }
}

/// A member of a type: what Viaduct's `getChildrenForElement` returns.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SchemaChild {
    Field(Node<FieldDefinition>),
    InputField(Node<InputValueDefinition>),
    EnumValue(Node<EnumValueDefinition>),
    Interface(Name),
    UnionMember(Name),
}

/// Identifies a member within its type. A field and an interface may share a name.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ChildKey {
    Type(Name),
    Member(Name),
}
impl ChildKey {
    pub fn name(&self) -> &Name {
        match self {
            Self::Type(name) | Self::Member(name) => name,
        }
    }
}

impl SchemaChild {
    pub fn name(&self) -> &Name {
        match self {
            Self::Field(field) => &field.name,
            Self::InputField(field) => &field.name,
            Self::EnumValue(value) => &value.value,
            Self::Interface(name) | Self::UnionMember(name) => name,
        }
    }

    pub fn key(&self) -> ChildKey {
        match self {
            Self::Interface(name) | Self::UnionMember(name) => ChildKey::Type(name.clone()),
            _ => ChildKey::Member(self.name().clone()),
        }
    }

    /// The named type this member refers to. Enum values refer to none.
    pub fn referenced_type(&self) -> Option<&Name> {
        match self {
            Self::Field(field) => Some(field.ty.inner_named_type()),
            Self::InputField(field) => Some(field.ty.inner_named_type()),
            Self::EnumValue(_) => None,
            Self::Interface(name) | Self::UnionMember(name) => Some(name),
        }
    }
}

/// Fields before interfaces. `None` for scalars, which have no members.
pub fn get_children_for_type(ty: &ExtendedType) -> Option<Vec<SchemaChild>> {
    Some(match ty {
        ExtendedType::Scalar(_) => return None,
        ExtendedType::Object(t) => fields_and_interfaces(&t.fields, &t.implements_interfaces),
        ExtendedType::Interface(t) => fields_and_interfaces(&t.fields, &t.implements_interfaces),
        ExtendedType::InputObject(t) => t.fields.values().map(|f| SchemaChild::InputField(f.node.clone())).collect(),
        ExtendedType::Enum(t) => t.values.values().map(|v| SchemaChild::EnumValue(v.node.clone())).collect(),
        ExtendedType::Union(t) => t.members.iter().map(|m| SchemaChild::UnionMember(m.name.clone())).collect(),
    })
}

fn fields_and_interfaces(
    fields: &IndexMap<Name, Component<FieldDefinition>>,
    interfaces: &IndexSet<ComponentName>,
) -> Vec<SchemaChild> {
    let fields = fields.values().map(|f| SchemaChild::Field(f.node.clone()));
    fields.chain(interfaces.iter().map(|i| SchemaChild::Interface(i.name.clone()))).collect()
}
