// Draft only. Source core/engine/runtime/src/test/kotlin/viaduct/engine/runtime/execution/IncrementalExecutionResultImplTest.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::incremental_execution_result::IncrementalExecutionResult;
use vd_engine_api::incremental_execution_result::PendingEntry;

// Kotlin line 31
pub struct IncrementalExecutionResultImplTest {

}

impl IncrementalExecutionResultImplTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn initial_result_retains_graphql_java_data_errors_and_extensions(&self) {
        let data = map_of(todo!("translate BinaryExpression at Kotlin line 35"));
        let error = GraphQLError::new_error()::message("name failed".to_owned())::build();
        let initial = ExecutionResult::new_execution_result()::data(data)::errors(vec![error])::extensions(map_of(todo!("translate BinaryExpression at Kotlin line 40")))::build();
        let pending = vec![PendingEntry::new("0".to_owned(), ResultPath::root_path(), "details".to_owned())];
        let result: ExecutionResult = IncrementalExecutionResultImpl::new(initial, pending, true, empty_flow());
        assert_same(data, result.get_data());
        assert_same(initial.errors, result.errors);
        assert_same(initial.extensions, result.extensions);
        assert!(result.is_data_present);
        assert_eq!(initial.to_specification() + map_of(todo!("translate BinaryExpression at Kotlin line 50"), todo!("translate BinaryExpression at Kotlin line 50")), result.to_specification());
    }

    pub fn initial_result_distinguishes_absent_data_from_explicit_null(&self, data_present: bool) {
        let builder = ExecutionResult::new_execution_result();
        if data_present { builder.data(None) };
        let result: ExecutionResult = IncrementalExecutionResultImpl::new(builder.build(), vec![], false, empty_flow());
        assert_null(result.get_data());
        assert_eq!(data_present, result.is_data_present);
        assert_eq!(data_present, result.to_specification().contains_key("data".to_owned()));
        assert_eq!(false, result.to_specification()["hasNext".to_owned()]);
        assert_eq!(vec![], result.to_specification()["pending".to_owned()]);
    }

    pub fn instrumentation_transforms_initial_fields_while_retaining_deferred_execution(&self) { todo!("translate CallExpression at Kotlin line 71") }

    pub fn real_deferred_work_announces_nested_groups_and_reports_failures(&self) { todo!("translate CallExpression at Kotlin line 106") }

    pub fn cancelling_a_transformed_result_stops_deferred_tasks_before_collection(&self) { todo!("translate CallExpression at Kotlin line 144") }

    pub fn stopping_response_collection_cancels_remaining_deferred_tasks(&self) { todo!("translate CallExpression at Kotlin line 171") }

    fn incremental_result(&self, work: Work) -> IncrementalExecutionResult {
        let ctx = mk_execution_parameters();
        let queue = CreateWorkQueue::new(work, self);
        return IncrementalExecutionResultImpl::new(ExecutionResult::new_execution_result()::data(HashMap::new())::build(), GetPendingEntries::new(ctx, queue.initial_groups), queue.initial_groups.is_not_empty(), MapIncrementalWorkEventsToResponseEvent::new(ctx, queue.events), todo!("translate CallableReferenceExpression at Kotlin line 214"));
    }
}
