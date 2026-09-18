// Draft only. Source core/engine/runtime/src/main/kotlin/viaduct/engine/runtime/ResolverDispatchStrategy.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::field_resolver_executor::FieldResolverExecutor;
use vd_engine_api::node_resolver_executor::NodeResolverExecutor;

// Kotlin line 6
pub trait ResolverDispatchStrategy {
    fn should_dispatch_immediately(&self, resolver: FieldResolverExecutor) -> bool;
    fn should_dispatch_immediately(&self, resolver: NodeResolverExecutor) -> bool;
}

// Kotlin line 12
pub struct RuntimeDispatchStrategy {

}

impl RuntimeDispatchStrategy {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn should_dispatch_immediately(&self, resolver: FieldResolverExecutor) -> bool { !resolver.is_batching }

    pub fn should_dispatch_immediately(&self, resolver: NodeResolverExecutor) -> bool { !resolver.is_batching }
}
