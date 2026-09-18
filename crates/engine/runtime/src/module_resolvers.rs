// Draft only. Source core/engine/runtime/src/main/kotlin/viaduct/engine/runtime/tenantloading/ModuleResolvers.kt
use std::collections::{HashMap, HashSet};
use vd_shared_bootstrap::execution_registry::ExecutionRegistryConfigFile;
use vd_engine_api::coordinate::Coordinate;
use vd_engine_api::engine_schema::EngineSchema;
use vd_engine_api::executor_factory::ExecutorFactory;
use vd_engine_api::field_resolver_executor::FieldResolverExecutor;
use vd_engine_api::node_resolver_executor::NodeResolverExecutor;
use vd_engine_api::tenant_module_exception::TenantModuleException;

// Kotlin line 11
pub struct ModuleResolvers {
    registry: ExecutionRegistryConfigFile,
    executor_factory: ExecutorFactory,
}

impl ModuleResolvers {
    pub fn new(registry: ExecutionRegistryConfigFile, executor_factory: ExecutorFactory) -> Self {
        Self { registry, executor_factory }
    }

    pub fn field_resolver_executors(&self, schema: EngineSchema) -> Vec<(Coordinate, FieldResolverExecutor)> {
        let filtered = filter_fields_by_schema(self.registry.fields, schema);
        validate_fields(filtered);
        return filtered.todo!("translate CallExpression at Kotlin line 24");
    }

    pub fn node_resolver_executors(&self, schema: EngineSchema) -> Vec<(String, NodeResolverExecutor)> {
        let filtered = filter_nodes_by_schema(self.registry.nodes, schema);
        validate_nodes(filtered);
        return filtered.todo!("translate CallExpression at Kotlin line 32");
    }

    pub fn to_string(&self) -> String { todo!("translate StringTemplateExpression at Kotlin line 37") }
}
