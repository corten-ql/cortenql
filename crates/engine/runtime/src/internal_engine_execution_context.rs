// Draft only. Source core/engine/runtime/src/main/kotlin/viaduct/engine/runtime/InternalEngineExecutionContext.kt
use std::collections::{HashMap, HashSet};
use vd_shared_apiannotations::internal_api::InternalApi;
use vd_engine_api::batch_execution_context::BatchExecutionContext;
use vd_engine_api::engine_execution_context::EngineExecutionContext;

// Kotlin line 7
pub trait InternalEngineExecutionContext {
    fn for_batch(&self, invocation_contexts: HashMap<KotlinAny, EngineExecutionContext>) -> EngineExecutionContext;
}

// Kotlin line 19
pub trait Runtime1EngineExecutionContext {
    fn impl_(&self) -> EngineExecutionContextImpl;
}
