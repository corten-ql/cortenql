// Draft only. Source core/engine/runtime/src/main/kotlin/viaduct/engine/runtime/CheckerSyncEngineObjectData.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::complete_selection_set_options::CompleteSelectionSetOptions;
use vd_engine_api::engine_execution_context::EngineExecutionContext;
use vd_engine_api::engine_object_data::EngineObjectData;
use vd_engine_api::engine_selection_set::EngineSelectionSet;
use vd_engine_api::required_selection_set::RequiredSelectionSet;
use vd_engine_api::resolver_instrumentation_context::ResolverInstrumentationContext;
use crate::object_engine_result::ObjectEngineResult;

// Kotlin line 13
pub struct CheckerSyncEngineObjectData {
    object_engine_result: ObjectEngineResult,
    delegate: SyncProxyEngineObjectData,
}

impl CheckerSyncEngineObjectData {
    pub fn new(object_engine_result: ObjectEngineResult, delegate: SyncProxyEngineObjectData) -> Self {
        Self { object_engine_result, delegate }
    }

    pub async fn complete_selection_set(&self, context: EngineExecutionContext, selection_set: RequiredSelectionSet, arguments: HashMap<String, Option<KotlinAny>>, options: CompleteSelectionSetOptions) -> ExecutionResult { context.as_impl().complete_selection_set(selection_set, self.object_engine_result, arguments, options) }
}

pub struct CheckerSyncEngineObjectData_Companion {

}

impl CheckerSyncEngineObjectData_Companion {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, object_engine_result: ObjectEngineResult, error_message: String, selection_set: Option<EngineSelectionSet>, instrumentation_context: Option<ResolverInstrumentationContext>) -> CheckerSyncEngineObjectData {
        let sync_data = SyncEngineObjectDataFactory::resolve(object_engine_result, error_message, selection_set, true, instrumentation_context);
        return CheckerSyncEngineObjectData::new(object_engine_result, sync_data);
    }
}
