// Draft only. Source core/engine/runtime/src/main/kotlin/viaduct/engine/runtime/FieldDataLoader.kt
use std::collections::{HashMap, HashSet};
use vd_shared_dataloader::internal_data_loader::BatchLoaderEnvironment;
use vd_shared_dataloader::data_loader::DataLoader;
use vd_engine_api::engine_execution_context::EngineExecutionContext;
use vd_engine_api::resolver_instrumentation_context::ResolverInstrumentationContext;
use vd_engine_api::field_resolver_executor::FieldResolverExecutor;

// Kotlin line 9
pub struct FieldDataLoader {
    resolver: FieldResolverExecutor,
    dispatch_strategy: ResolverDispatchStrategy,
}

impl FieldDataLoader {
    pub fn new(resolver: FieldResolverExecutor, dispatch_strategy: ResolverDispatchStrategy) -> Self {
        Self { resolver, dispatch_strategy }
    }

    pub async fn load_by_key(&self, key: Selector, context: EngineExecutionContext, instrumentation_context: Option<ResolverInstrumentationContext>) -> Result<Option<KotlinAny>> {
        return internal_data_loader.load(key, ResolverInvocationContext::new(context, instrumentation_context)).unwrap_or_else(|| todo!("map exception to Result at Kotlin line 26"));
    }

    pub async fn internal_load(&self, keys: HashSet<Selector>, environment: BatchLoaderEnvironment<Selector>) -> HashMap<Selector, Result<Option<KotlinAny>>> {
        let invocation = invocation_context_for_batch_load_from_keys(keys, environment);
        return self.resolver.batch_resolve(keys.to_list(), invocation.execution_context, invocation.instrumentation_context);
    }

    pub fn should_use_immediate_dispatch(&self) -> bool { self.dispatch_strategy.should_dispatch_immediately(self.resolver) }
}
