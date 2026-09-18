// Draft only. Source core/engine/runtime/src/test/kotlin/viaduct/engine/runtime/execution/CreateWorkQueueTest.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 29
pub struct CreateWorkQueueTest {

}

impl CreateWorkQueueTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn tasks_start_before_collection(&self) { todo!("translate CallExpression at Kotlin line 33") }

    pub fn completion_bursts_larger_than_the_buffer_deliver_every_result(&self) { todo!("translate CallExpression at Kotlin line 53") }

    pub fn late_collection_receives_every_batch_after_execution_finishes(&self) { todo!("translate CallExpression at Kotlin line 68") }

    pub fn slow_collection_does_not_delay_nested_tasks(&self) { todo!("translate CallExpression at Kotlin line 95") }

    pub fn cancelling_before_collection_stops_outstanding_tasks(&self) { todo!("translate CallExpression at Kotlin line 136") }

    pub fn cancelling_before_execution_starts_prevents_tasks_from_running(&self) { todo!("translate CallExpression at Kotlin line 158") }

    pub fn cancelling_after_execution_finishes_discards_buffered_events(&self) { todo!("translate CallExpression at Kotlin line 175") }

    pub fn request_cancellation_stops_execution_before_collection(&self) { todo!("translate CallExpression at Kotlin line 187") }

    pub fn request_cancellation_releases_tasks_waiting_to_report_completions(&self) { todo!("translate CallExpression at Kotlin line 211") }

    pub fn producer_failures_reach_a_late_collector_without_cancelling_its_scope(&self) { todo!("translate CallExpression at Kotlin line 237") }

    pub fn empty_work_terminates_without_pending_groups(&self) { todo!("translate CallExpression at Kotlin line 250") }

    pub fn shared_results_are_delivered_once_while_unrelated_tasks_continue(&self) { todo!("translate CallExpression at Kotlin line 258") }

    pub fn nested_work_extends_its_current_group_before_it_succeeds(&self) { todo!("translate CallExpression at Kotlin line 298") }

    pub fn shared_values_use_a_pending_group_while_a_longer_path_group_waits(&self) { todo!("translate CallExpression at Kotlin line 331") }

    pub fn skipped_groups_make_their_children_pending(&self) { todo!("translate CallExpression at Kotlin line 374") }

    pub fn shared_values_use_the_longest_announced_path_even_if_that_group_is_still_pending(&self) { todo!("translate CallExpression at Kotlin line 405") }

    pub fn failed_groups_cancel_orphan_work_and_suppress_children_without_cancelling_siblings(&self) { todo!("translate CallExpression at Kotlin line 428") }

    pub fn late_successful_results_from_cancelled_tasks_do_not_add_work_to_surviving_groups(&self) { todo!("translate CallExpression at Kotlin line 466") }

    pub fn failure_of_one_participant_does_not_cancel_a_shared_task_needed_by_another(&self) { todo!("translate CallExpression at Kotlin line 509") }

    pub fn shared_failures_are_retained_for_a_waiting_group(&self) { todo!("translate CallExpression at Kotlin line 529") }

    pub fn a_newly_pending_group_can_deliver_already_completed_shared_results(&self) { todo!("translate CallExpression at Kotlin line 550") }

    pub fn shared_values_do_not_use_a_failed_owner_from_the_same_completion_batch(&self) { todo!("translate CallExpression at Kotlin line 572") }

    pub fn graph_ql_exceptions_fail_their_groups_without_failing_the_stream(&self) { todo!("translate CallExpression at Kotlin line 588") }

    pub fn nullable_errors_travel_with_values_and_do_not_fail_the_group(&self) { todo!("translate CallExpression at Kotlin line 597") }

    pub fn consumer_stopping_cancels_outstanding_tasks(&self) { todo!("translate CallExpression at Kotlin line 609") }

    pub fn unexpected_exceptions_terminate_the_stream_and_cancel_other_tasks(&self) { todo!("translate CallExpression at Kotlin line 632") }

    pub fn a_second_collector_cannot_rerun_request_work(&self) { todo!("translate CallExpression at Kotlin line 657") }

    pub fn task_cancellation_terminates_the_stream_instead_of_waiting_for_a_missing_result(&self) { todo!("translate CallExpression at Kotlin line 665") }

    pub fn cancelling_the_task_coroutine_reports_cancellation_alongside_other_completions(&self) { todo!("translate CallExpression at Kotlin line 672") }

    fn group(&self, label: String, parent: Option<DeferDeliveryGroup>) -> Inferred { DeferDeliveryGroup::new(ResultPath::root_path(), label, parent) }

    fn task(&self, groups: DeferDeliveryGroup, execute: Box<dyn Fn() -> ExecutionGroupResult>) -> Inferred { ExecutionGroupTask::new(groups.to_set(), ResultPath::root_path(), execute) }

    fn work(&self, tasks: ExecutionGroupTask) -> Inferred { Work::new(tasks.todo!("translate CallExpression at Kotlin line 699").to_set(), tasks.to_list()) }

    fn result(&self, field: String, work: Work) -> Inferred { ExecutionGroupResult::new(map_of(todo!("translate BinaryExpression at Kotlin line 704")), vec![], work) }

    fn error(&self, message: String) -> GraphQLError { GraphQLError::new_error()::message(message)::build() }

    fn fields(&self, events: Vec<WorkEvent>) -> Inferred { events.filter_is_instance().todo!("translate CallExpression at Kotlin line 709") }

    fn successes(&self, events: Vec<WorkEvent>) -> Inferred { events.filter_is_instance().todo!("translate CallExpression at Kotlin line 713") }
}
