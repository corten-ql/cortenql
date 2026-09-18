// Draft only. Source core/engine/runtime/src/main/kotlin/viaduct/engine/runtime/DispatcherExecutionContext.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::engine_execution_context::EngineExecutionContext;
use vd_engine_api::field_resolver_executor::FieldResolverExecutor;
use vd_engine_api::node_resolver_executor::NodeResolverExecutor;

// Kotlin line 7
pub trait DispatcherExecutionContext {
    fn field_data_loader(&self, resolver: FieldResolverExecutor) -> FieldLoader;
    fn node_data_loader(&self, resolver: NodeResolverExecutor) -> NodeDataLoader;
}
