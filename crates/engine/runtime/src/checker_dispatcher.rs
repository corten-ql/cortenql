// Draft only. Source core/engine/runtime/src/main/kotlin/viaduct/engine/runtime/CheckerDispatcher.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::checker_metadata::CheckerMetadata;
use vd_engine_api::checker_result::CheckerResult;
use vd_engine_api::engine_execution_context::EngineExecutionContext;
use vd_engine_api::required_selection_set::RequiredSelectionSet;
use vd_engine_api::checker_executor::CheckerExecutor;

// Kotlin line 9
pub trait CheckerDispatcher {
    fn required_selection_sets(&self) -> HashMap<String, Option<RequiredSelectionSet>>;
    fn variable_definitions(&self) -> HashMap<String, ResolverVariableDefinitions>;
    fn checker_metadata(&self) -> Option<CheckerMetadata> { None }
    fn executor(&self) -> CheckerExecutor;
    async fn execute(&self, arguments: HashMap<String, Option<KotlinAny>>, object_data_factories: HashMap<String, EngineObjectDataFactory>, context: EngineExecutionContext, checker_type: CheckerType) -> CheckerResult;
}
