// Draft only. Source core/engine/runtime/src/main/kotlin/viaduct/engine/runtime/execution/GetPendingEntries.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::incremental_execution_result::PendingEntry;

// Kotlin line 5
pub struct GetPendingEntries {

}

impl GetPendingEntries {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn invoke(&self, ctx: ExecutionParameters, new_groups: Vec<DeferDeliveryGroup>) -> Vec<PendingEntry> { new_groups.todo!("translate CallExpression at Kotlin line 14") }
}
