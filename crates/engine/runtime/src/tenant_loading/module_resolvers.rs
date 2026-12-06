//! The resolvers that a tenant module hands the engine.
use std::fmt;
use std::hash::Hash;
use std::sync::Arc;

use apollo_compiler::collections::IndexMap;
use log::warn;
use vd_engine_api::coordinate::Coordinate;
use vd_engine_api::engine_schema::EngineSchema;
use vd_engine_api::exceptions::TenantModuleException;
use vd_engine_api::field_resolver_executor::FieldResolverExecutor;
use vd_engine_api::node_resolver_executor::NodeResolverExecutor;
use vd_shared_errors::throwable::Throwable;

pub type FieldExecutors = Vec<(Coordinate, Arc<dyn FieldResolverExecutor>)>;
pub type NodeExecutors = Vec<(String, Arc<dyn NodeResolverExecutor>)>;

/// Creates an executor when the service starts. Its errors are errors of the service's build.
pub type CreateExecutor<E> = Arc<dyn Fn() -> Result<Arc<E>, Throwable> + Send + Sync>;

/// The resolvers of one module: for which fields and node types they are, and how to create them.
///
/// Resolvers for types and fields that the schema does not have are left out, since a module may be
/// written for a larger schema. Two resolvers for the same field or node are a
/// [`TenantModuleException`], and so is any failure of that kind while creating them.
#[derive(Clone)]
pub struct ModuleResolvers {
    name: String,
    fields: Vec<(Coordinate, CreateExecutor<dyn FieldResolverExecutor>)>,
    nodes: Vec<(String, CreateExecutor<dyn NodeResolverExecutor>)>,
}
impl ModuleResolvers {
    pub fn new(name: impl Into<String>) -> Self {
        Self { name: name.into(), fields: vec![], nodes: vec![] }
    }
    /// A module of executors that already exist.
    pub fn of_executors(name: impl Into<String>, fields: FieldExecutors, nodes: NodeExecutors) -> Self {
        let fields = fields.into_iter().map(|(coordinate, executor)| (coordinate, ready(executor)));
        let nodes = nodes.into_iter().map(|(type_name, executor)| (type_name, ready(executor)));
        Self { name: name.into(), fields: fields.collect(), nodes: nodes.collect() }
    }
    pub fn with_field(
        mut self,
        type_name: impl Into<String>,
        field_name: impl Into<String>,
        create: CreateExecutor<dyn FieldResolverExecutor>,
    ) -> Self {
        self.fields.push(((type_name.into(), field_name.into()), create));
        self
    }
    pub fn with_node(mut self, type_name: impl Into<String>, create: CreateExecutor<dyn NodeResolverExecutor>) -> Self {
        self.nodes.push((type_name.into(), create));
        self
    }
    pub fn name(&self) -> &str {
        &self.name
    }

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

fn ready<E: ?Sized + Send + Sync + 'static>(executor: Arc<E>) -> CreateExecutor<E> {
    Arc::new(move || Ok(executor.clone()))
}

/// Whether the field is on an object type of the schema.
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

fn check_duplicates<K: Hash + Eq, T>(
    items: &[(K, T)],
    message: impl Fn(&(K, T), &(K, T)) -> String,
) -> Result<(), Throwable> {
    let mut seen = IndexMap::default();
    for item in items {
        if let Some(first) = seen.insert(&item.0, item) {
            return Err(TenantModuleException::new(message(first, item), None).into());
        }
    }
    Ok(())
}
