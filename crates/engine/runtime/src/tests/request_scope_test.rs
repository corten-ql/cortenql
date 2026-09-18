// Draft only. Source core/engine/runtime/src/test/kotlin/viaduct/engine/runtime/execution/RequestScopeTest.kt
use std::collections::{HashMap, HashSet};
use vd_shared_deferred::deferred_extensions::as_deferred;
use vd_shared_deferred::deferred_extensions::completable_deferred;
use vd_shared_deferred::deferred_extensions::then_apply;
use crate::request_scope_cancellation_exception::RequestScopeCancellationException;

// Kotlin line 40
pub struct RequestScopeTest {

}

impl RequestScopeTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn cancels_child_jobs_after_block_completes(&self) { todo!("translate CallExpression at Kotlin line 44") }

    pub fn nested_scopes_reuse_the_supervisor_and_leave_cleanup_to_the_outer_scope(&self) { todo!("translate CallExpression at Kotlin line 67") }

    pub fn nested_scopes_keep_the_scoped_future_parent_active(&self) { todo!("translate CallExpression at Kotlin line 96") }

    pub fn cancels_the_supervisor_when_the_block_fails(&self) { todo!("translate CallExpression at Kotlin line 108") }

    pub fn cancels_child_jobs_when_the_block_cancels_itself(&self) { todo!("translate CallExpression at Kotlin line 135") }

    pub fn cancellation_propagates_through_multiple_job_levels(&self) { todo!("translate CallExpression at Kotlin line 160") }

    pub fn normal_cleanup_uses_request_scope_cancellation_exception(&self) { todo!("translate CallExpression at Kotlin line 185") }

    pub fn creates_a_new_supervisor_when_the_captured_request_scope_has_finished(&self) { todo!("translate CallExpression at Kotlin line 198") }

    pub fn waits_for_child_cleanup_before_returning(&self) { todo!("translate CallExpression at Kotlin line 218") }

    pub fn cancelled_nested_caller_waits_for_execution_cleanup(&self) { verify_nested_cleanup(false) }

    pub fn timed_out_nested_caller_waits_for_execution_cleanup(&self) { verify_nested_cleanup(true) }

    fn verify_nested_cleanup(&self, times_out: bool) -> Inferred { todo!("translate CallExpression at Kotlin line 263") }

    pub fn already_cancelled_caller_never_starts_nested_execution(&self) { todo!("translate CallExpression at Kotlin line 310") }

    pub fn uncaught_non_exception_throwable_cancels_request_while_ordinary_failure_stays_isolated(&self) { todo!("translate CallExpression at Kotlin line 323") }

    pub fn fatal_background_completion_handler_cancels_request_and_siblings(&self) { todo!("translate CallExpression at Kotlin line 346") }

    pub fn isolated_scope_fatal_future_leaves_production_request_active(&self) { todo!("translate CallExpression at Kotlin line 368") }

    pub fn fatal_future_cancels_nested_sibling_request_body_and_all_shared_scope_work(&self) { todo!("translate CallExpression at Kotlin line 390") }
}
