// Draft only. Source core/engine/runtime/src/test/kotlin/viaduct/engine/runtime/execution/YieldIncrementalResultsTest.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::incremental_execution_result::IncrementalEntry;
use vd_engine_api::incremental_execution_result::IncrementalExecutionResult;

// Kotlin line 21
pub struct YieldIncrementalResultsTest {

}

impl YieldIncrementalResultsTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn without_deferred_tasks_the_response_is_complete(&self) { todo!("translate CallExpression at Kotlin line 24") }

    pub fn initial_pending_groups_lead_to_nested_patches_and_completion(&self) { todo!("translate CallExpression at Kotlin line 37") }

    pub fn deferred_tasks_run_before_collection_and_retain_their_results(&self) { todo!("translate CallExpression at Kotlin line 80") }

    pub fn cancelling_an_uncollected_result_stops_its_deferred_tasks(&self) { todo!("translate CallExpression at Kotlin line 100") }

    fn initial_result(&self, data: HashMap<String, Option<KotlinAny>>, errors: Vec<GraphQLError>) -> ExecutionResult { ExecutionResult::new_execution_result()::data(data)::errors(errors)::build() }
}
