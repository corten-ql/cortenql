// Draft only. Source core/engine/runtime/src/main/kotlin/viaduct/engine/runtime/execution/GetIncrementalStreamUpdateResult.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::incremental_execution_result::CompletedEntry;
use vd_engine_api::incremental_execution_result::IncrementalEntry;
use vd_engine_api::incremental_execution_result::PendingEntry;

// Kotlin line 8
pub struct GetIncrementalStreamUpdateResult {

}

impl GetIncrementalStreamUpdateResult {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn invoke(&self, has_next: bool, completed: Vec<CompletedEntry>, incremental: Vec<IncrementalEntry>, pending: Vec<PendingEntry>) -> Update { UpdateExecutionResultImpl::new(has_next, incremental, completed, pending) }
}
