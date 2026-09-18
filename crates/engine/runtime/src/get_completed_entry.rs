// Draft only. Source core/engine/runtime/src/main/kotlin/viaduct/engine/runtime/execution/GetCompletedEntry.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::incremental_execution_result::CompletedEntry;

// Kotlin line 6
pub struct GetCompletedEntry {

}

impl GetCompletedEntry {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn invoke(&self, ctx: ExecutionParameters, group: DeferDeliveryGroup, errors: Vec<GraphQLError>) -> CompletedEntry { CompletedEntry::new(ctx.constants.ensure_id(group), errors) }
}
