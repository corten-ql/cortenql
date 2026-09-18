// Draft only. Source core/engine/api/src/testFixtures/kotlin/viaduct/engine/runtime/execution/ExecutionGroupsContract.kt
use std::collections::{HashMap, HashSet};
use crate::incremental_execution_result::IncrementalEntry;
use crate::incremental_execution_result::IncrementalExecutionResult;
use crate::tests::engine_test_module::EngineTestModule;
use crate::tests::mocks::create_engine_object_data;

// Kotlin line 20
pub trait ExecutionGroupsContract {
    fn incremental_execution_modes(&self) -> Vec<bool> { vec![false, true] }
    fn overlapping_groups_complete_once_including_deferred_list_subfields(&self) -> Inferred { todo!("translate CallExpression at Kotlin line 26") }
    fn merged_object_occurrences_retain_nested_defer_results(&self) -> Inferred { todo!("translate CallExpression at Kotlin line 88") }
    fn a_deferred_nullable_field_error_belongs_to_its_response(&self) -> Inferred { todo!("translate CallExpression at Kotlin line 124") }
    fn a_deferred_non_null_error_respects_its_delivery_boundary(&self) -> Inferred { todo!("translate CallExpression at Kotlin line 146") }
    fn collect_updates(&self) -> Vec<Update> { todo!("translate CallExpression at Kotlin line 170").todo!("translate CallExpression at Kotlin line 170") }
    fn patches(&self, updates: Vec<Update>) -> Vec<(Vec<KotlinAny>, HashMap<String, Option<KotlinAny>>)> {
        let groups = (pending + updates.todo!("translate CallExpression at Kotlin line 179")).todo!("translate CallExpression at Kotlin line 179");
        return updates.todo!("translate CallExpression at Kotlin line 180").todo!("translate CallExpression at Kotlin line 180");
    }
    fn with_incremental_execution_modes(&self, test: Box<dyn Fn(bool) -> ()>) -> Inferred { self.incremental_execution_modes.todo!("translate CallExpression at Kotlin line 187") }
}
