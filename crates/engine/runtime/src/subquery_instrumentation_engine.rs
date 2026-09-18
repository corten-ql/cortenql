// Draft only. Source core/engine/runtime/src/main/kotlin/viaduct/engine/runtime/SubqueryInstrumentationEngine.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::engine_execution_context::EngineExecutionContext;
use vd_engine_api::engine_object_data::EngineObjectData;
use vd_engine_api::engine_selection_set::EngineSelectionSet;
use vd_engine_api::resolve_selection_set_options::ResolveSelectionSetOptions;
use vd_engine_api::resolver_instrumentation_context::ResolverInstrumentationContext;

// Kotlin line 9
pub trait SubqueryInstrumentationEngine {
    async fn resolve_selection_set(&self, execution_handle: ExecutionHandle, selection_set: EngineSelectionSet, options: ResolveSelectionSetOptions, instrumentation_context: Option<ResolverInstrumentationContext>) -> Sync;
}
