// Draft only. Source core/engine/api/src/main/kotlin/viaduct/engine/api/spi/CheckerExecutor.kt
use std::collections::{HashMap, HashSet};
use crate::checker_metadata::CheckerMetadata;
use crate::checker_result::CheckerResult;
use crate::engine_execution_context::EngineExecutionContext;
use crate::engine_object_data::EngineObjectData;
use crate::required_selection_set::RequiredSelectionSet;

// Kotlin line 9
pub trait CheckerExecutor {
    fn required_selection_sets(&self) -> HashMap<String, Option<RequiredSelectionSet>> { HashMap::new() }
    fn checker_metadata(&self) -> Option<CheckerMetadata> { None }
    async fn execute(&self, arguments: HashMap<String, Option<KotlinAny>>, object_data_map: HashMap<String, Sync>, context: EngineExecutionContext, checker_type: CheckerType) -> CheckerResult;
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CheckerExecutor_CheckerType {
    FIELD,
    TYPE
}
