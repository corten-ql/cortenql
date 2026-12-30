//! A schema together with what the engine derives from it once.
//!
//! [`EngineSchema`] is any schema, and [`FullSchema`] marks the one that resolvers work on.
use std::collections::HashSet;
use std::fmt;
use std::hash::{Hash, Hasher};
use std::ops::Deref;
use std::sync::{Arc, OnceLock};

use apollo_compiler::Name;
use cortenql_graphql::default_schema_factory::DefaultDirective;
use cortenql_graphql::graphql_schema::GraphQLSchema;
use cortenql_graphql::type_relations::GraphQLTypeRelations;

/// A schema and the relations between its types. Cheap to clone, but expensive to create, so create
/// one per schema and not one per request.
#[derive(Clone)]
pub struct EngineSchema {
    inner: Arc<Inner>,
}

/// The shared part of an [`EngineSchema`].
struct Inner {
    schema: GraphQLSchema,
    rels: GraphQLTypeRelations,
    /// Computed on first use by `collect_mutation_namespaces`.
    mutation_namespace_types: OnceLock<HashSet<Name>>,
}

impl EngineSchema {
    /// Computes the relations between the types, which is why this is expensive.
    pub fn new(schema: GraphQLSchema) -> Self {
        let rels = GraphQLTypeRelations::new(&schema);
        Self { inner: Arc::new(Inner { schema, rels, mutation_namespace_types: OnceLock::new() }) }
    }
    /// The schema itself.
    pub fn schema(&self) -> &GraphQLSchema {
        &self.inner.schema
    }
    /// Which types implement an interface or belong to a union, and the reverse.
    pub fn rels(&self) -> &GraphQLTypeRelations {
        &self.inner.rels
    }
    /// Whether this is a `@namespaceType` that the mutation type reaches through other such types.
    pub fn is_mutation_namespace_type(&self, type_name: &str) -> bool {
        self.inner
            .mutation_namespace_types
            .get_or_init(|| collect_mutation_namespaces(&self.inner.schema))
            .contains(type_name)
    }
}

/// The object types with `@namespaceType` that are reachable from the mutation type through fields whose
/// types are such types too.
fn collect_mutation_namespaces(schema: &GraphQLSchema) -> HashSet<Name> {
    let directive = DefaultDirective::NamespaceType.directive_name();
    let mut namespaces = HashSet::new();
    let mut to_visit: Vec<&Name> = schema.schema_definition.mutation.iter().map(|root| &root.name).collect();
    while let Some(parent) = to_visit.pop() {
        for field in schema.get_object(parent).into_iter().flat_map(|parent| parent.fields.values()) {
            let name = field.ty.inner_named_type();
            let is_namespace = schema.get_object(name).is_some_and(|object| object.directives.has(directive));
            if is_namespace && namespaces.insert(name.clone()) {
                to_visit.push(name);
            }
        }
    }
    namespaces
}

/// Whether both wrap the same schema instance.
impl PartialEq for EngineSchema {
    fn eq(&self, other: &Self) -> bool {
        self.inner.schema.same(&other.inner.schema)
    }
}
impl Eq for EngineSchema {}
impl Hash for EngineSchema {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.inner.schema.address().hash(state);
    }
}
impl fmt::Debug for EngineSchema {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("EngineSchema").finish_non_exhaustive()
    }
}

/// The full schema of an engine, as opposed to one scoped for clients. The type documents that a
/// value is meant to be the full schema. It does not check it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FullSchema {
    schema: EngineSchema,
}
impl FullSchema {
    /// Wraps `schema` in a new [`EngineSchema`].
    pub fn new(schema: GraphQLSchema) -> Self {
        Self { schema: EngineSchema::new(schema) }
    }
}
impl From<EngineSchema> for FullSchema {
    fn from(schema: EngineSchema) -> Self {
        Self { schema }
    }
}
impl Deref for FullSchema {
    type Target = EngineSchema;
    fn deref(&self) -> &EngineSchema {
        &self.schema
    }
}
