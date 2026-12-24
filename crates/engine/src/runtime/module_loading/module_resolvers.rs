//! The resolvers that a module hands the engine.
//!
//! A [`ModuleResolvers`] is the engine's view of a module. The module runtime builds one for each module,
//! and `dispatcher_registry_factory` turns them into the dispatcher registry.
use std::fmt;
use std::hash::Hash;
use std::sync::Arc;

use apollo_compiler::collections::IndexMap;
use cortenql_errors::throwable::{IllegalArgumentException, Throwable};
use cortenql_graphql::parsed_selections::FragmentDefinitions;
use cortenql_graphql::validation::{validate_document, ValidationErrorType};
use log::warn;

use crate::api::coordinate::Coordinate;
use crate::api::engine_schema::EngineSchema;
use crate::api::exceptions::ModuleException;
use crate::api::field_resolver_executor::FieldResolverExecutor;
use crate::api::node_resolver_executor::NodeResolverExecutor;

/// Field resolver executors with the coordinates of their fields.
pub type FieldExecutors = Vec<(Coordinate, Arc<dyn FieldResolverExecutor>)>;
/// Node resolver executors with the names of their types.
pub type NodeExecutors = Vec<(String, Arc<dyn NodeResolverExecutor>)>;

/// Creates an executor when the service starts. Its errors are errors of the service's build.
pub type CreateExecutor<E> = Arc<dyn Fn() -> Result<Arc<E>, Throwable> + Send + Sync>;

/// The resolvers of one module: for which fields and node types they are, and how to create them.
///
/// Resolvers for types and fields that the schema does not have are left out, since a module may be
/// written for a larger schema. Two resolvers for the same field or node are a
/// [`ModuleException`], and so is any failure of that kind while creating them.
#[derive(Clone)]
pub struct ModuleResolvers {
    /// For messages.
    name: String,
    /// The field resolvers, in the order in which they were added.
    fields: Vec<(Coordinate, CreateExecutor<dyn FieldResolverExecutor>)>,
    /// The node resolvers, in the order in which they were added.
    nodes: Vec<(String, CreateExecutor<dyn NodeResolverExecutor>)>,
    /// The named fragments that the resolvers can use.
    fragments: Arc<FragmentDefinitions>,
}
impl ModuleResolvers {
    /// A module without resolvers. The name is for messages.
    pub fn new(name: impl Into<String>) -> Self {
        Self { name: name.into(), fields: vec![], nodes: vec![], fragments: Arc::default() }
    }
    /// A module of executors that already exist.
    pub fn of_executors(name: impl Into<String>, fields: FieldExecutors, nodes: NodeExecutors) -> Self {
        let fields = fields.into_iter().map(|(coordinate, executor)| (coordinate, ready(executor)));
        let nodes = nodes.into_iter().map(|(type_name, executor)| (type_name, ready(executor)));
        Self { fields: fields.collect(), nodes: nodes.collect(), ..Self::new(name) }
    }
    /// Adds the resolver of a field. `create` runs each time the executors are asked for.
    pub fn with_field(
        mut self,
        type_name: impl Into<String>,
        field_name: impl Into<String>,
        create: CreateExecutor<dyn FieldResolverExecutor>,
    ) -> Self {
        self.fields.push(((type_name.into(), field_name.into()), create));
        self
    }
    /// Adds the resolver of a node type. `create` runs each time the executors are asked for.
    pub fn with_node(mut self, type_name: impl Into<String>, create: CreateExecutor<dyn NodeResolverExecutor>) -> Self {
        self.nodes.push((type_name.into(), create));
        self
    }
    /// Sets the named fragments of the module, for [`check_fragments`](Self::check_fragments). The resolvers have them
    /// already.
    pub fn with_fragments(mut self, fragments: Arc<FragmentDefinitions>) -> Self {
        self.fragments = fragments;
        self
    }
    /// The name that the module was created with.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Fails with an `IllegalArgumentException` if a named fragment does not fit `schema`, also if nothing uses it.
    pub fn check_fragments(&self, schema: &EngineSchema) -> Result<(), Throwable> {
        let mut errors = validate_document(schema.schema(), &self.fragments.to_document());
        // There is no operation, so the rule finds every fragment unused.
        errors.retain(|error| error.error_type != ValidationErrorType::UnusedFragment);
        if errors.is_empty() {
            return Ok(());
        }
        let errors = errors.iter().map(|error| format!("\n{}", error.message)).collect::<String>();
        Err(IllegalArgumentException(format!("The named fragments of {self} do not fit the schema:{errors}")).into())
    }

    /// Creates the executors of the fields that `schema` has, in the order in which they were added.
    ///
    /// Unknown fields are left out with a warning. Fails if an executor cannot be created, or with a
    /// `ModuleException` if two are for the same field.
    pub fn field_resolver_executors(&self, schema: &EngineSchema) -> Result<FieldExecutors, Throwable> {
        let is_known = |((type_name, field_name), _): &&(Coordinate, _)| is_known_field(schema, type_name, field_name);
        let known = self.fields.iter().filter(is_known);
        let executors = known.map(|(coordinate, create)| Ok((coordinate.clone(), create()?)));
        let executors = executors.collect::<Result<FieldExecutors, Throwable>>()?;
        check_duplicates(&executors, |first, second| {
            let ((type_name, field_name), executor) = second;
            let (one, other) = (&first.1.metadata().name, &executor.metadata().name);
            format!(
                "Duplicate resolver for type {type_name} and field {field_name}: {one} and {other} both define this \
                 field."
            )
        })?;
        Ok(executors)
    }

    /// Creates the executors of the node types that `schema` has, in the order in which they were added.
    ///
    /// Types that are unknown, not objects, or do not implement `Node` are left out with a warning. Fails if an
    /// executor cannot be created, or with a `ModuleException` if two are for the same type.
    pub fn node_resolver_executors(&self, schema: &EngineSchema) -> Result<NodeExecutors, Throwable> {
        let known = self.nodes.iter().filter(|(type_name, _)| is_known_node(schema, type_name));
        let executors = known.map(|(type_name, create)| Ok((type_name.clone(), create()?)));
        let executors = executors.collect::<Result<NodeExecutors, Throwable>>()?;
        check_duplicates(&executors, |first, second| {
            let (one, other) = (&first.1.metadata().name, &second.1.metadata().name);
            format!("Duplicate node resolver for type {}: {one} and {other} both define this node.", second.0)
        })?;
        Ok(executors)
    }
}
/// Names the module in error messages.
impl fmt::Display for ModuleResolvers {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "module '{}'", self.name)
    }
}

/// A creator that returns an executor that exists already.
fn ready<E: ?Sized + Send + Sync + 'static>(executor: Arc<E>) -> CreateExecutor<E> {
    Arc::new(move || Ok(executor.clone()))
}

/// Whether the field is on an object type of the schema. Logs a warning that says why if it is not.
pub(super) fn is_known_field(schema: &EngineSchema, type_name: &str, field_name: &str) -> bool {
    let schema = schema.schema();
    let Some(object) = schema.get_object(type_name) else {
        if schema.types.contains_key(type_name) {
            warn!("Found resolver code for type {type_name} which is not a GraphQL Object type.");
        } else {
            let coordinate = format!("{type_name}.{field_name}");
            warn!("Found resolver code for {coordinate}, but type {type_name} is not defined in the schema.");
        }
        return false;
    };
    let is_known = object.fields.contains_key(field_name);
    if !is_known {
        let coordinate = format!("{type_name}.{field_name}");
        warn!("Found resolver code for {coordinate}, but field {field_name} is not defined on type {type_name}.");
    }
    is_known
}

/// Whether the type is an object type of the schema that implements `Node`.
///
/// Logs a warning that says why if it is not.
pub(super) fn is_known_node(schema: &EngineSchema, type_name: &str) -> bool {
    let schema = schema.schema();
    match schema.get_object(type_name) {
        None if schema.types.contains_key(type_name) => {
            warn!("Found resolver code for type {type_name} which is not a GraphQL Object type.");
            false
        }
        None => {
            warn!("Found node resolver code for {type_name} which is unknown in the schema.");
            false
        }
        Some(object) if !object.implements_interfaces.contains("Node") => {
            warn!("Found node resolver for {type_name} which does not implement Node.");
            false
        }
        Some(_) => true,
    }
}

/// Fails with a `ModuleException` if two items have the same key. `message` gets the first and the second.
fn check_duplicates<K: Hash + Eq, T>(
    items: &[(K, T)],
    message: impl Fn(&(K, T), &(K, T)) -> String,
) -> Result<(), Throwable> {
    let mut seen = IndexMap::default();
    for item in items {
        if let Some(first) = seen.insert(&item.0, item) {
            return Err(ModuleException::new(message(first, item), None).into());
        }
    }
    Ok(())
}
