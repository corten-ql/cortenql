// Draft only. Source core/engine/runtime/src/test/kotlin/viaduct/engine/runtime/execution/CompleteExecutionGroupTest.kt
use std::collections::{HashMap, HashSet};
use crate::field_resolution_result::FieldResolutionResult;
use crate::value::Value;
use crate::composite_local_context::CompositeLocalContext;

// Kotlin line 28
pub struct CompleteExecutionGroupTest {

}

impl CompleteExecutionGroupTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn empty_group_returns_empty_data_errors_and_work(&self) { todo!("translate CallExpression at Kotlin line 31") }

    pub fn waits_for_the_supplied_fields_and_preserves_aliases_and_order(&self) { todo!("translate CallExpression at Kotlin line 50") }

    pub fn nullable_errors_preserve_sibling_data_and_stay_separate_from_parent_and_other_groups(&self) { todo!("translate CallExpression at Kotlin line 74") }

    pub fn non_null_field_failure_nulls_only_its_group(&self) { todo!("translate CallExpression at Kotlin line 100") }

    pub fn asynchronous_non_null_failure_returns_group_errors_without_leaking_to_the_parent(&self) { todo!("translate CallExpression at Kotlin line 123") }

    fn resolved(&self, value: Option<KotlinAny>) -> Inferred { FieldResolutionResult::new(value, vec![], CompositeLocalContext::empty, HashMap::new(), value) }
}

pub struct CompleteExecutionGroupTest_BuildResultTests {
    field_error: Inferred,
}

impl CompleteExecutionGroupTest_BuildResultTests {
    pub fn new() -> Self {
        Self { field_error: GraphQLError::new_error()::message("failed".to_owned())::path(vec!["a".to_owned()])::build() }
    }

    pub fn successful_completion_preserves_data_errors_and_nested_work_without_running_it(&self) {
        let group = DeferDeliveryGroup::new(ResultPath::root_path()::segment("obj".to_owned()), "child".to_owned(), None);
        let task = todo!("translate CallExpression at Kotlin line 152");
        let work = Work::new(set_of(group), vec![task]);
        let data = map_of(todo!("translate BinaryExpression at Kotlin line 154"), todo!("translate BinaryExpression at Kotlin line 154"));
        let result = CompleteExecutionGroup::build_result(Result::success(ExecutionPlanResult::new(data, work)), vec![self.field_error]);
        assert_eq!(data, result.data);
        result.errors.should_contain_exactly(self.field_error);
        assert_eq!(work, result.work);
    }

    pub fn non_null_failure_returns_no_data_or_work(&self) {
        let result = CompleteExecutionGroup::build_result(Result::failure(non_null_failure()), vec![self.field_error]);
        assert_null(result.data);
        result.errors.should_contain_exactly(self.field_error);
        assert_eq!(Work::empty, result.work);
    }

    pub fn field_completion_failure_returns_no_data_or_work(&self) {
        let failure = FieldCompletionException::new(vec![self.field_error]);
        let result = CompleteExecutionGroup::build_result(Result::failure(failure), vec![self.field_error]);
        assert_null(result.data);
        result.errors.should_contain_exactly(self.field_error);
        assert_eq!(Work::empty, result.work);
    }

    pub fn expected_completion_failures_without_recorded_errors_are_rethrown(&self) {
        let failures = vec![non_null_failure(), FieldCompletionException::new(vec![self.field_error])];
        todo!("translate ForExpression at Kotlin line 187");
    }

    pub fn unexpected_failure_is_rethrown_even_with_recorded_errors(&self) {
        let failure = IllegalStateException::new("engine failure".to_owned());
        let thrown = todo!("translate CallExpression at Kotlin line 199");
        assert_same(failure, thrown);
    }

    pub fn cancellation_is_rethrown_even_with_recorded_errors(&self) {
        let cancellation = CancellationException::new("cancelled".to_owned());
        let thrown = todo!("translate CallExpression at Kotlin line 210");
        assert_same(cancellation, thrown);
    }

    fn non_null_failure(&self) -> NonNullableFieldWasNullException {
        let path = ResultPath::root_path()::segment("a".to_owned());
        let step_info = ExecutionStepInfo::new_execution_step_info()::type_(GraphQLNonNull::non_null(Scalars::graph_ql_int))::path(path)::build();
        return NonNullableFieldWasNullException::new(step_info, path);
    }
}
