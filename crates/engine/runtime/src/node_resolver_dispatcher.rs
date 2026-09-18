// Draft only. Source core/engine/runtime/src/main/kotlin/viaduct/engine/runtime/NodeResolverDispatcher.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::engine_execution_context::EngineExecutionContext;
use vd_engine_api::engine_object_data::EngineObjectData;
use vd_engine_api::engine_selection_set::EngineSelectionSet;
use vd_engine_api::resolver_metadata::ResolverMetadata;
use vd_engine_api::resolver_instrumentation_context::ResolverInstrumentationContext;

// Kotlin line 9
pub trait NodeResolverDispatcher {
    fn resolver_metadata(&self) -> ResolverMetadata;
    fn is_selective(&self) -> bool;
    fn is_batching(&self) -> bool;
    async fn resolve(&self, id: String, selections: EngineSelectionSet, context: EngineExecutionContext, instrumentation_context: Option<ResolverInstrumentationContext>) -> EngineObjectData;
}
