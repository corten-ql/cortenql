// Draft only. Source core/engine/runtime/src/test/kotlin/viaduct/engine/runtime/ObjectEngineResultImplTest.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::checker_result::CheckerResult;
use vd_engine_api::checker_result_context::CheckerResultContext;
use vd_engine_api::field_directives::FieldDirectives;
use vd_engine_api::tests::mocks::MockCheckerErrorResult;
use crate::composite_local_context::CompositeLocalContext;
use crate::object_engine_result::ObjectEngineResult;

// Kotlin line 45
pub struct ObjectEngineResultImplTest {
    test_scope: Inferred,
    graph_ql_object_type: GraphQLObjectType,
}

impl ObjectEngineResultImplTest {
    pub fn new() -> Self {
        Self { test_scope: CoroutineScope::new(Dispatchers::default + SupervisorJob::new()), graph_ql_object_type: mockk() }
    }

    fn new_oer(&self) -> Inferred { ObjectEngineResultImpl::new_for_type(self.graph_ql_object_type) }

    pub fn test_write_first_read_later(&self) {
        todo!("translate CallExpression at Kotlin line 53");
    }

    pub fn test_read_first_write_later(&self) {
        todo!("translate CallExpression at Kotlin line 70");
    }

    pub fn test_concurrent_compute_if_absent_attempts(&self) {
        todo!("translate CallExpression at Kotlin line 96");
    }

    pub fn test_error_propagation(&self) {
        todo!("translate CallExpression at Kotlin line 122");
    }

    pub fn test_fetch_with_arguments(&self) {
        todo!("translate CallExpression at Kotlin line 150");
    }

    pub fn test_fetch_with_alias(&self) {
        todo!("translate CallExpression at Kotlin line 177");
    }

    pub fn response_key_uses_alias_when_present(&self) {
        assert_eq!("test".to_owned(), ObjectEngineResult::Key::new("test".to_owned())::response_key);
        assert_eq!("alias".to_owned(), ObjectEngineResult::Key::new("test".to_owned(), "alias".to_owned())::response_key);
    }

    pub fn test_fetch_with_alias_alias_matches_field_name(&self) {
        todo!("translate CallExpression at Kotlin line 210");
    }

    pub fn test_stress_test_with_concurrent_reads_and_writes(&self) {
        todo!("translate CallExpression at Kotlin line 235");
    }

    pub fn test_race_between_multiple_claim_attempts(&self) {
        todo!("translate CallExpression at Kotlin line 280");
    }

    pub fn test_race_between_readers_and_writer(&self) {
        todo!("translate CallExpression at Kotlin line 316");
    }

    pub fn test_race_between_compute_if_absent_and_read(&self) {
        todo!("translate CallExpression at Kotlin line 369");
    }

    pub fn test_compute_if_absent_failing_prevents_subsequent_claims(&self) {
        todo!("translate CallExpression at Kotlin line 405");
    }

    pub fn test_compute_if_absent_with_success(&self) {
        todo!("translate CallExpression at Kotlin line 446");
    }

    pub fn test_compute_if_absent_with_exception(&self) {
        todo!("translate CallExpression at Kotlin line 474");
    }

    pub fn test_concurrent_compute_if_absent_calls(&self) {
        todo!("translate CallExpression at Kotlin line 504");
    }

    pub fn test_race_between_computation_and_fetch(&self) {
        todo!("translate CallExpression at Kotlin line 540");
    }

    pub fn test_cancellation_during_compute_if_absent(&self) {
        todo!("translate CallExpression at Kotlin line 587");
    }

    pub fn test_concurrent_reads_with_delayed_write(&self) {
        todo!("translate CallExpression at Kotlin line 627");
    }

    pub fn test_fetch_in_pending_and_resolved_exceptionally_states(&self) {
        todo!("translate CallExpression at Kotlin line 666");
    }

    pub fn test_resolved_exception_or_null_in_resolved_state(&self) {
        todo!("translate CallExpression at Kotlin line 684");
    }

    pub fn test_resolved_exception_or_null_in_resolved_exceptionally_state(&self) {
        todo!("translate CallExpression at Kotlin line 694");
    }

    pub fn test_resolve_to_null_completes_lazy_resolution_state(&self) -> Inferred { todo!("translate CallExpression at Kotlin line 707") }

    pub fn test_fetch_after_resolve_to_null_returns_null(&self) -> Inferred { todo!("translate CallExpression at Kotlin line 716") }

    pub fn test_is_resolved_to_null_returns_false_for_normally_resolved_oer(&self) -> Inferred { todo!("translate CallExpression at Kotlin line 729") }
}

pub struct ObjectEngineResultImplTest_FetchFieldResultForResolver {
    key: Inferred,
}

impl ObjectEngineResultImplTest_FetchFieldResultForResolver {
    pub fn new() -> Self {
        Self { key: ObjectEngineResult::Key::new("field".to_owned()) }
    }

    pub fn returns_successful_field_result(&self) -> Inferred { todo!("translate CallExpression at Kotlin line 741") }

    pub fn raw_field_errors_take_precedence_over_checker_errors(&self) -> Inferred { todo!("translate CallExpression at Kotlin line 750") }

    pub fn passes_field_directives_to_checker_policy(&self) -> Inferred { todo!("translate CallExpression at Kotlin line 766") }

    fn field_result(&self, errors: Vec<GraphQLError>) -> Inferred { FieldResolutionResult::new("value".to_owned(), errors, CompositeLocalContext::empty, HashMap::new(), "value".to_owned()) }

    fn with_field_result(&self, result: FieldResolutionResult, checker_result: CheckerResult) -> Inferred { todo!("translate CallExpression at Kotlin line 798") }
}

pub struct ObjectEngineResultImplTest_NewFromMap {

}

impl ObjectEngineResultImplTest_NewFromMap {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn new_from_map_with_nested_data_and_errors(&self) {
        todo!("translate CallExpression at Kotlin line 810");
    }

    pub fn new_from_map_with_aliases_variables_and_arguments_from_both_selection_and_schema(&self) {
        todo!("translate CallExpression at Kotlin line 892");
    }

    pub fn new_from_map_with_multiple_fields_selected_with_aliases(&self) {
        todo!("translate CallExpression at Kotlin line 966");
    }

    pub fn new_from_map_converts___typename_selection(&self) {
        todo!("translate CallExpression at Kotlin line 1022");
    }

    pub fn new_from_map_with_a_widening_spread(&self) {
        todo!("translate CallExpression at Kotlin line 1045");
    }

    pub fn new_from_map_with_a_narrowing_spread(&self) {
        todo!("translate CallExpression at Kotlin line 1077");
    }

    pub fn new_from_map_with_a_nested_narrowing_spread(&self) {
        todo!("translate CallExpression at Kotlin line 1109");
    }

    pub fn new_from_map_with_list_of_objects(&self) {
        todo!("translate CallExpression at Kotlin line 1146");
    }

    pub fn new_from_map_with_nested_objects(&self) {
        todo!("translate CallExpression at Kotlin line 1183");
    }

    pub fn new_from_map_with_a_nested_narrowing_spread_unselected_type(&self) {
        todo!("translate CallExpression at Kotlin line 1224");
    }

    pub fn new_from_map_with_a_nested_narrowing_spread_abstract_selections_only(&self) {
        todo!("translate CallExpression at Kotlin line 1259");
    }

    pub fn new_from_map_with_an_abstract_abstract_spread(&self) {
        todo!("translate CallExpression at Kotlin line 1294");
    }

    pub fn regression_new_from_map_ignores_unselected_data(&self) {
        todo!("translate CallExpression at Kotlin line 1331");
    }
}
