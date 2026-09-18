// Draft only. Source core/engine/runtime/src/test/kotlin/viaduct/engine/runtime/execution/CollectExecutionGroupsTest.kt
use std::collections::{HashMap, HashSet};
use crate::field_resolution_result::FieldResolutionResult;
use crate::value::Value;
use crate::composite_local_context::CompositeLocalContext;
use vd_engine_api::viaduct_data_fetching_environment::engine_execution_context;

// Kotlin line 26
pub struct CollectExecutionGroupsTest {

}

impl CollectExecutionGroupsTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn empty_map_creates_no_tasks(&self) { todo!("translate CallExpression at Kotlin line 29") }

    pub fn tasks_complete_only_their_fields_when_run_and_preserve_aliases_and_paths(&self) { todo!("translate CallExpression at Kotlin line 41") }

    pub fn overlapping_defers_share_one_task_for_their_common_fields(&self) { todo!("translate CallExpression at Kotlin line 77") }

    pub fn task_failures_do_not_affect_parent_errors_or_sibling_tasks(&self) { todo!("translate CallExpression at Kotlin line 109") }

    pub fn missing_delivery_groups_fail_when_collecting_tasks(&self) { todo!("translate CallExpression at Kotlin line 148") }

    fn resolved(&self, value: Option<KotlinAny>) -> Inferred { FieldResolutionResult::new(value, vec![], CompositeLocalContext::empty, HashMap::new(), value) }
}
