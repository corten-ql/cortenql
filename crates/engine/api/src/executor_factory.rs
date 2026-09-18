// Draft only. Source core/engine/api/src/main/kotlin/viaduct/engine/api/spi/ExecutorFactory.kt
use std::collections::{HashMap, HashSet};
use vd_shared_bootstrap::execution_registry::FieldEntryConfig;
use vd_shared_bootstrap::execution_registry::NodeEntryConfig;
use crate::engine_schema::EngineSchema;

// Kotlin line 7
pub trait ExecutorFactory {
    fn create_field_resolver_executor(&self, config_data: FieldEntryConfig, schema: EngineSchema) -> FieldResolverExecutor;
    fn create_node_resolver_executor(&self, config_data: NodeEntryConfig, schema: EngineSchema) -> NodeResolverExecutor;
}
