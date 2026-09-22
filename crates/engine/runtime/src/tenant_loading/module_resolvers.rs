use std::fmt;
use std::hash::Hash;
use std::sync::Arc;

use apollo_compiler::collections::IndexMap;
use log::warn;
use serde_json::{Map, Value};
use vd_engine_api::coordinate::Coordinate;
use vd_engine_api::engine_schema::EngineSchema;
use vd_engine_api::exceptions::TenantModuleException;
use vd_engine_api::executor_factory::ExecutorFactory;
use vd_engine_api::field_resolver_executor::FieldResolverExecutor;
use vd_engine_api::node_resolver_executor::NodeResolverExecutor;
use vd_shared_bootstrap::execution_registry::{ExecutionRegistryConfigFile, FieldEntryConfig, NodeEntryConfig};
use vd_shared_errors::throwable::Throwable;

pub type FieldExecutors = Vec<(Coordinate, Arc<dyn FieldResolverExecutor>)>;
pub type NodeExecutors = Vec<(String, Arc<dyn NodeResolverExecutor>)>;

/// The resolvers of one module, as listed in its registry config.
///
/// Skips entries for types and fields that the schema does not have, since a module may be compiled
/// against a larger schema. Fails with a [`TenantModuleException`] if two entries have the same
/// coordinate.
pub struct ModuleResolvers {
    registry: Arc<ExecutionRegistryConfigFile>,
    executor_factory: Arc<dyn ExecutorFactory>,
}
impl ModuleResolvers {
    pub fn new(registry: Arc<ExecutionRegistryConfigFile>, executor_factory: Arc<dyn ExecutorFactory>) -> Self {
        Self { registry, executor_factory }
    }
    /// A module that exists only in code.
    pub fn of_executors(tenant_name: &str, api_name: &str, fields: FieldExecutors, nodes: NodeExecutors) -> Self {
        let field_entry = |((type_name, field_name), executor): &(Coordinate, Arc<dyn FieldResolverExecutor>)| {
            FieldEntryConfig {
                type_name: type_name.clone(),
                field_name: field_name.clone(),
                is_batching: executor.is_batching(),
                is_selective: executor.is_selective(),
                attribution: executor.metadata().name.clone(),
                object_selections: None,
                query_selections: None,
                tenant_api_data: Map::new(),
            }
        };
        let node_entry = |(type_name, executor): &(String, Arc<dyn NodeResolverExecutor>)| NodeEntryConfig {
            type_name: type_name.clone(),
            is_batching: executor.is_batching(),
            is_selective: executor.is_selective(),
            attribution: executor.metadata().name.clone(),
            tenant_api_data: Map::new(),
        };
        let registry = ExecutionRegistryConfigFile {
            tenant_name: Some(tenant_name.to_owned()),
            api_name: Some(api_name.to_owned()),
            fields: fields.iter().map(field_entry).collect(),
            nodes: nodes.iter().map(node_entry).collect(),
            ..ExecutionRegistryConfigFile::new("ExistingExecutors")
        };
        let executors =
            ExistingExecutors { fields: fields.into_iter().collect(), nodes: nodes.into_iter().collect() };
        Self::new(Arc::new(registry), Arc::new(executors))
    }

    pub fn field_resolver_executors(&self, schema: &EngineSchema) -> Result<FieldExecutors, Throwable> {
        let entries = filter_fields_by_schema(&self.registry.fields, schema);
        validate_fields(entries.iter().copied())?;
        let create = |entry: &FieldEntryConfig| {
            let executor = self.executor_factory.create_field_resolver_executor(entry, schema)?;
            Ok(((entry.type_name.clone(), entry.field_name.clone()), executor))
        };
        entries.into_iter().map(create).collect()
    }

    pub fn node_resolver_executors(&self, schema: &EngineSchema) -> Result<NodeExecutors, Throwable> {
        let entries = filter_nodes_by_schema(&self.registry.nodes, schema);
        validate_nodes(entries.iter().copied())?;
        let create = |entry: &NodeEntryConfig| {
            let executor = self.executor_factory.create_node_resolver_executor(entry, schema)?;
            Ok((entry.type_name.clone(), executor))
        };
        entries.into_iter().map(create).collect()
    }
}
impl fmt::Display for ModuleResolvers {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let ExecutionRegistryConfigFile { tenant_name, api_name, executor_factory, .. } = &*self.registry;
        let (tenant, api) = (tenant_name.as_deref().unwrap_or("null"), api_name.as_deref().unwrap_or("null"));
        write!(f, "ModuleResolvers(tenant={tenant}, api={api}, executorFactory={executor_factory})")
    }
}

struct ExistingExecutors {
    fields: IndexMap<Coordinate, Arc<dyn FieldResolverExecutor>>,
    nodes: IndexMap<String, Arc<dyn NodeResolverExecutor>>,
}
impl ExecutorFactory for ExistingExecutors {
    fn create_field_resolver_executor(
        &self,
        entry: &FieldEntryConfig,
        _: &EngineSchema,
    ) -> Result<Arc<dyn FieldResolverExecutor>, Throwable> {
        Ok(self.fields[&(entry.type_name.clone(), entry.field_name.clone())].clone())
    }
    fn create_node_resolver_executor(
        &self,
        entry: &NodeEntryConfig,
        _: &EngineSchema,
    ) -> Result<Arc<dyn NodeResolverExecutor>, Throwable> {
        Ok(self.nodes[&entry.type_name].clone())
    }
}

/// The entries for fields of object types in the schema.
pub(super) fn filter_fields_by_schema<'a>(
    fields: &'a [FieldEntryConfig],
    schema: &EngineSchema,
) -> Vec<&'a FieldEntryConfig> {
    let schema = schema.schema();
    let is_known = |FieldEntryConfig { type_name, field_name, .. }: &FieldEntryConfig| {
        let Some(object) = schema.get_object(type_name) else {
            if schema.types.contains_key(type_name.as_str()) {
                warn!("Found resolver code for type {type_name} which is not a GraphQL Object type.");
            } else {
                warn!(
                    "Found resolver code for {type_name}.{field_name}, \
                     but type {type_name} is not defined in the schema."
                );
            }
            return false;
        };
        let is_known = object.fields.contains_key(field_name.as_str());
        if !is_known {
            warn!(
                "Found resolver code for {type_name}.{field_name}, \
                 but field {field_name} is not defined on type {type_name}."
            );
        }
        is_known
    };
    fields.iter().filter(|entry| is_known(entry)).collect()
}

/// The entries for object types in the schema that implement `Node`.
pub(super) fn filter_nodes_by_schema<'a>(
    nodes: &'a [NodeEntryConfig],
    schema: &EngineSchema,
) -> Vec<&'a NodeEntryConfig> {
    let schema = schema.schema();
    let is_known = |NodeEntryConfig { type_name, .. }: &NodeEntryConfig| match schema.get_object(type_name) {
        None if schema.types.contains_key(type_name.as_str()) => {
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
    };
    nodes.iter().filter(|entry| is_known(entry)).collect()
}

/// Checks for duplicates, without a schema.
pub fn validate_schema_free(registry: &ExecutionRegistryConfigFile) -> Result<(), Throwable> {
    validate_fields(&registry.fields)?;
    validate_nodes(&registry.nodes)
}

fn validate_fields<'a>(fields: impl IntoIterator<Item = &'a FieldEntryConfig>) -> Result<(), Throwable> {
    let key = |entry: &'a FieldEntryConfig| (&entry.type_name, &entry.field_name);
    check_duplicates(fields, key, |first, second| {
        let (one, other) = (resolver_class(&first.tenant_api_data), resolver_class(&second.tenant_api_data));
        let FieldEntryConfig { type_name, field_name, .. } = second;
        format!(
            "Duplicate resolver for type {type_name} and field {field_name}: \
             {one} and {other} both define this field."
        )
    })
}

fn validate_nodes<'a>(nodes: impl IntoIterator<Item = &'a NodeEntryConfig>) -> Result<(), Throwable> {
    check_duplicates(nodes, |entry| &entry.type_name, |first, second| {
        let (one, other) = (resolver_class(&first.tenant_api_data), resolver_class(&second.tenant_api_data));
        format!("Duplicate node resolver for type {}: {one} and {other} both define this node.", second.type_name)
    })
}

fn resolver_class(data: &Map<String, Value>) -> String {
    match data.get("resolverClass") {
        Some(Value::String(name)) => name.clone(),
        other => other.unwrap_or(&Value::Null).to_string(),
    }
}

fn check_duplicates<'a, K: Hash + Eq, T: 'a>(
    items: impl IntoIterator<Item = &'a T>,
    key: impl Fn(&'a T) -> K,
    message: impl Fn(&T, &T) -> String,
) -> Result<(), Throwable> {
    let mut seen = IndexMap::default();
    for item in items {
        if let Some(first) = seen.insert(key(item), item) {
            return Err(TenantModuleException::new(message(first, item), None).into());
        }
    }
    Ok(())
}
