// Draft only. Source core/engine/runtime/src/main/kotlin/viaduct/engine/runtime/execution/MapIncrementalWorkEventsToResponseEvent.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::incremental_execution_result::CompletedEntry;
use vd_engine_api::incremental_execution_result::IncrementalEntry;
use vd_engine_api::incremental_execution_result::PendingEntry;

// Kotlin line 10
pub struct MapIncrementalWorkEventsToResponseEvent {

}

impl MapIncrementalWorkEventsToResponseEvent {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn invoke(&self, ctx: ExecutionParameters, work_event_stream: Flow<Vec<WorkEvent>>) -> Flow<Update> { work_event_stream.todo!("translate CallExpression at Kotlin line 19") }
}
