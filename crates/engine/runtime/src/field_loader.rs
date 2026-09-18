// Draft only. Source core/engine/runtime/src/main/kotlin/viaduct/engine/runtime/FieldLoader.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::engine_execution_context::EngineExecutionContext;
use vd_engine_api::resolver_instrumentation_context::ResolverInstrumentationContext;
use vd_engine_api::field_resolver_executor::FieldResolverExecutor;

// Kotlin line 7
pub trait FieldLoader {
    async fn load_by_key(&self, key: Selector, context: EngineExecutionContext, instrumentation_context: Option<ResolverInstrumentationContext>) -> Result<Option<KotlinAny>>;
}
