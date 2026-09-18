// Draft only. Source core/engine/runtime/src/test/kotlin/viaduct/engine/runtime/execution/OperationCancellationContractTest.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::engine::Engine;
use vd_engine_api::tests::engine_test_module::EngineTestModule;

// Kotlin line 12
pub struct OperationCancellationContractTest {
    pub sites_not_cancelled: Inferred,
}

impl OperationCancellationContractTest {
    pub fn new() -> Self {
        Self { sites_not_cancelled: set_of(CancellationSite::batch_resolver, CancellationSite::nested_caller, CancellationSite::nested_query) }
    }

    pub fn run_cancellation_test(&self, module: EngineTestModule, block: Inferred) -> Inferred { module.run_incremental_engine_test(false, block) }

    pub fn cancellation_reaches_nested_resolution_and_leaves_a_concurrent_operation_running(&self, nested: OperationType) {
        todo!("translate SuperExpression at Kotlin line 26").cancellation_reaches_nested_resolution_and_leaves_a_concurrent_operation_running(nested);
    }

    pub fn cancellation_stops_checkers_variables_providers_and_batch_resolvers(&self, kind: String) {
        todo!("translate SuperExpression at Kotlin line 33").cancellation_stops_checkers_variables_providers_and_batch_resolvers(kind);
    }

    pub fn a_mutation_checker_that_cancels_the_coroutine_it_runs_on_fails_its_own_mutation_and_later_mutations_still_run(&self, kind: String) {
        todo!("translate SuperExpression at Kotlin line 40").a_mutation_checker_that_cancels_the_coroutine_it_runs_on_fails_its_own_mutation_and_later_mutations_still_run(kind);
    }

    pub fn work_whose_dependency_ends_after_cancellation_never_starts(&self, batched: bool) {
        todo!("translate SuperExpression at Kotlin line 47").work_whose_dependency_ends_after_cancellation_never_starts(batched);
    }

    pub fn a_batch_not_yet_dispatched_when_its_operation_is_cancelled_is_never_dispatched(&self, cancel: bool) {
        todo!("translate SuperExpression at Kotlin line 54").a_batch_not_yet_dispatched_when_its_operation_is_cancelled_is_never_dispatched(cancel);
    }

    pub fn the_canceller_does_not_wait_for_tenant_cleanup(&self) {
        todo!("translate SuperExpression at Kotlin line 60").the_canceller_does_not_wait_for_tenant_cleanup();
    }

    pub fn a_nested_mutation_stops_before_its_locally_cancelled_caller_can_start_another(&self) {
        todo!("translate SuperExpression at Kotlin line 66").a_nested_mutation_stops_before_its_locally_cancelled_caller_can_start_another();
    }
}
