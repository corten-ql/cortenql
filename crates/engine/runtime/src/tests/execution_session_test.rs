// Draft only. Source core/engine/runtime/src/test/kotlin/viaduct/engine/runtime/execution/ExecutionSessionTest.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::incremental_execution_result::CompletedEntry;
use vd_engine_api::incremental_execution_result::IncrementalEntry;
use vd_engine_api::incremental_execution_result::IncrementalExecutionResult;
use vd_engine_api::incremental_execution_result::PendingEntry;
use vd_engine_api::i_viaduct_instrumentation::IncrementalExecutionInstrumentationContext;
use vd_engine_api::i_viaduct_instrumentation::ViaductInstrumentationBase;
use vd_engine_api::viaduct_modern_gj_instrumentation::ViaductModernGJInstrumentation;
use vd_engine_api::coroutine_interop::CoroutineInterop;
use crate::dispatcher_local_context::DispatcherLocalContext;

// Kotlin line 65
pub struct ExecutionSessionTest {

}

impl ExecutionSessionTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn execution_group_instrumentation_failures_preserve_healthy_delivery_groups(&self, failure: String) { todo!("translate CallExpression at Kotlin line 70") }

    pub fn execution_group_instrumentation_propagates_cancellation_and_fatal_errors(&self, failure: String) { todo!("translate CallExpression at Kotlin line 128") }

    pub fn pruned_unresolved_work_does_not_delay_the_final_response(&self, keep_healthy_group: bool) { todo!("translate CallExpression at Kotlin line 157") }

    fn observed_session(&self, context: IncrementalExecutionInstrumentationContext) -> Inferred { todo!("translate CallExpression at Kotlin line 206") }

    fn observer(&self, initial: Box<dyn Fn(ExecutionResult) -> ()>, update: Box<dyn Fn(Update) -> ()>, completed: Box<dyn Fn(Option<KotlinError>) -> ()>) -> Inferred { todo!("translate ObjectLiteralExpression at Kotlin line 212") }

    pub fn wrapped_coroutine_execution_strategy_reports_each_incremental_callback_once_and_uses_the_configured_dispatcher(&self) { todo!("translate CallExpression at Kotlin line 222") }

    pub fn wrapped_coroutine_execution_strategy_delivers_incremental_results_without_incremental_instrumentation(&self) { todo!("translate CallExpression at Kotlin line 309") }

    pub fn wrapped_coroutine_execution_strategy_skips_the_incremental_hook_when_incremental_execution_is_disabled(&self) { todo!("translate CallExpression at Kotlin line 341") }

    pub fn a_failure_to_create_the_observer_does_not_prevent_incremental_results_from_being_delivered(&self) { todo!("translate CallExpression at Kotlin line 376") }

    pub fn incremental_completion_is_reported_after_cleanup_even_if_the_caller_has_not_read_updates(&self) { todo!("translate CallExpression at Kotlin line 388") }

    pub fn ordinary_responses_call_instrumentation_before_execution_and_report_the_initial_result_and_completion(&self) { todo!("translate CallExpression at Kotlin line 421") }

    pub fn execution_failures_before_the_initial_result_still_complete_instrumentation(&self) { todo!("translate CallExpression at Kotlin line 453") }

    pub fn incremental_failure_and_cancellation_each_invoke_on_completed_once(&self) { todo!("translate CallExpression at Kotlin line 482") }

    pub fn observer_callback_failures_do_not_prevent_initial_results_or_updates_from_being_delivered(&self) { todo!("translate CallExpression at Kotlin line 512") }

    pub fn complete_responses_are_returned_after_request_cleanup(&self) { todo!("translate CallExpression at Kotlin line 541") }

    pub fn updates_start_before_collection_while_the_initial_result_is_available(&self) { todo!("translate CallExpression at Kotlin line 568") }

    pub fn cancellation_discards_buffered_updates_before_or_after_execution_finishes(&self) { todo!("translate CallExpression at Kotlin line 600") }

    pub fn cancel_preserves_its_cause_while_discarding_buffered_updates_and_stopping_execution(&self) { todo!("translate CallExpression at Kotlin line 655") }

    pub fn cancelling_an_uncollected_transformed_result_releases_execution(&self) { todo!("translate CallExpression at Kotlin line 688") }

    pub fn reader_failures_cancel_remaining_work(&self) { todo!("translate CallExpression at Kotlin line 712") }

    pub fn producer_failures_reach_the_caller_before_and_after_initial_delivery(&self) { todo!("translate CallExpression at Kotlin line 735") }

    pub fn cancelling_the_caller_cancels_an_uncollected_result(&self) { todo!("translate CallExpression at Kotlin line 762") }

    pub fn cancelling_the_initial_future_cancels_resolution(&self) { todo!("translate CallExpression at Kotlin line 785") }

    pub fn cancellation_before_the_producer_starts_completes_both_futures(&self) { todo!("translate CallExpression at Kotlin line 807") }

    fn initial(&self, updates: Flow<Update>, cancel: Box<dyn Fn() -> ()>) -> Inferred { IncrementalExecutionResultImpl::new(ExecutionResult::new_execution_result()::data(HashMap::new())::build(), vec![PendingEntry::new("0".to_owned(), ResultPath::root_path(), "later".to_owned())], true, updates, cancel) }

    fn update(&self, has_next: bool) -> Update { UpdateExecutionResultImpl::new(has_next, vec![], if has_next { vec![] } else { vec![CompletedEntry::new("0".to_owned(), vec![])] }, vec![]) }
}
