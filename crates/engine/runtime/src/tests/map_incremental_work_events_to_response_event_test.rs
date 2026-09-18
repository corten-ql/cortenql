// Draft only. Source core/engine/runtime/src/test/kotlin/viaduct/engine/runtime/execution/MapIncrementalWorkEventsToResponseEventTest.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 14
pub struct MapIncrementalWorkEventsToResponseEventTest {

}

impl MapIncrementalWorkEventsToResponseEventTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn batches_combine_values_completions_new_groups_and_termination(&self) { todo!("translate CallExpression at Kotlin line 17") }

    pub fn termination_without_group_events_omits_empty_collections(&self) { todo!("translate CallExpression at Kotlin line 64") }

    pub fn producer_failures_reach_the_response_reader(&self) { todo!("translate CallExpression at Kotlin line 75") }

    fn error(&self, message: String) -> GraphQLError { GraphQLError::new_error()::message(message)::build() }
}
