// Draft only. Source core/engine/api/src/main/kotlin/viaduct/engine/api/Engine.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 5
pub trait Engine {
    fn schema(&self) -> EngineSchema;
    fn supports_incremental_execution(&self) -> bool { false }
    async fn execute(&self, execution_input: ExecutionInput, incremental_execution: bool) -> ExecutionResult;
    async fn resolve_selection_set(&self, execution_handle: ExecutionHandle, selection_set: EngineSelectionSet, options: ResolveSelectionSetOptions) -> Sync;
    async fn resolve_root_field_reference(&self, execution_handle: ExecutionHandle, root_field_path: Vec<String>, arguments: HashMap<String, Option<KotlinAny>>, selection_set: EngineSelectionSet, options: ResolveRootFieldReferenceOptions) -> Option<EngineObjectData>;
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Engine_OperationType {
    QUERY,
    MUTATION
}
