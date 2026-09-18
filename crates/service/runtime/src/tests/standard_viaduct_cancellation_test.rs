// Draft only. Source core/service/runtime/src/test/kotlin/viaduct/service/runtime/StandardViaductCancellationTest.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::engine::Engine;
use vd_engine_api::incremental_execution_result::PendingEntry;
use vd_engine_runtime::incremental_execution_result_impl::IncrementalExecutionResultImpl;
use vd_service_api::execution_input::ExecutionInput;
use vd_service_api::execution_result::ExecutionResult;
use vd_service_api::schema_id::SchemaId;

// Kotlin line 44
pub struct StandardViaductCancellationTest {
    input: Inferred,
}

impl StandardViaductCancellationTest {
    pub fn new() -> Self {
        Self { input: ExecutionInput::create("{ __typename ... @defer { test } }".to_owned(), Any::new()) }
    }

    pub fn cancelling_the_coroutine_calling_execute_cancels_the_engine_call(&self) -> Inferred { todo!("translate CallExpression at Kotlin line 54") }

    pub fn cancelling_the_future_returned_by_execute_async_cancels_the_engine_call(&self) -> Inferred { todo!("translate CallExpression at Kotlin line 67") }

    pub fn cancelling_a_reactive_execute_collector_before_the_first_result_cancels_the_engine_call(&self) -> Inferred { todo!("translate CallExpression at Kotlin line 87") }

    pub fn cancelling_one_call_leaves_a_concurrent_call_through_the_same_instance_running(&self, entry_point: EntryPoint) -> Inferred { todo!("translate CallExpression at Kotlin line 105") }

    pub fn ending_reactive_execute_collection_after_the_first_result_cancels_the_incremental_result(&self, end: CollectionEnd) -> Inferred { todo!("translate CallExpression at Kotlin line 163") }

    async fn collect_first(&self, on_first: Box<dyn Fn() -> ()>) -> Inferred { todo!("translate CallExpression at Kotlin line 194") }

    fn signal_test(&self, block: Inferred) { todo!("translate CallExpression at Kotlin line 199") }

    fn viaduct_over(&self, engine: Engine) -> StandardViaduct {
        let registry = mockk();
        todo!("translate BinaryExpression at Kotlin line 203");
// REVIEW excluded engine selector:         return StandardViaduct::new(registry, mockk(), FlagManager::disabled);
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StandardViaductCancellationTest_EntryPoint {
    EXECUTE,
    EXECUTE_ASYNC,
    REACTIVE_EXECUTE
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StandardViaductCancellationTest_CollectionEnd {
    CANCELLED,
    TAKES_FIRST_RESULT,
    FAILS
}

pub struct StandardViaductCancellationTest_SuspendedEngineCall {
    pub incremental_execution: bool,
    pub entered: Inferred,
    pub cancelled: Inferred,
    pub engine: Inferred,
}

impl StandardViaductCancellationTest_SuspendedEngineCall {
    pub fn new(incremental_execution: bool) -> Self {
        Self { incremental_execution, entered: CompletableDeferred::new(), cancelled: CompletableDeferred::new(), engine: mockk() }
    }
}
