// Draft only. Source core/engine/runtime/src/main/kotlin/viaduct/engine/runtime/FieldResolverDispatcher.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::engine_execution_context::EngineExecutionContext;
use vd_engine_api::engine_selection_set::EngineSelectionSet;
use vd_engine_api::required_selection_set::RequiredSelectionSet;
use vd_engine_api::resolver_metadata::ResolverMetadata;
use vd_engine_api::resolver_instrumentation_context::ResolverInstrumentationContext;

// Kotlin line 9
pub trait FieldResolverDispatcher {
    fn object_selection_set(&self) -> Option<RequiredSelectionSet>;
    fn query_selection_set(&self) -> Option<RequiredSelectionSet>;
    fn is_selective(&self) -> bool;
    fn variable_definitions(&self) -> ResolverVariableDefinitions;
    fn has_required_selection_sets(&self) -> bool;
    fn resolver_metadata(&self) -> ResolverMetadata;
    async fn resolve(&self, arguments: HashMap<String, Option<KotlinAny>>, object_value_factory: EngineObjectDataFactory, query_value_factory: EngineObjectDataFactory, selections: Option<EngineSelectionSet>, context: EngineExecutionContext, instrumentation_context: Option<ResolverInstrumentationContext>) -> Option<KotlinAny>;
}
