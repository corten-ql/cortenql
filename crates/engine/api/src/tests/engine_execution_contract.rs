// Draft only. Source core/engine/api/src/testFixtures/kotlin/viaduct/engine/runtime/execution/EngineExecutionContract.kt
use std::collections::{HashMap, HashSet};
use vd_engine_wiring::engine_configuration::EngineConfiguration;
use crate::execution_input::ExecutionInput;
use crate::incremental_execution_result::IncrementalEntry;
use crate::incremental_execution_result::IncrementalExecutionResult;
use crate::tests::engine_test_module::EngineTestModule;
use crate::tests::feature_test::feature_test_default;
use vd_engine_runtime::dispatcher_local_context::DispatcherLocalContext;

// Kotlin line 36
pub trait EngineExecutionContract {
    fn execute_returns_an_incremental_result_before_deferred_work_completes(&self) {
        let release = CompletableDeferred::new();
        todo!("translate CallExpression at Kotlin line 41").todo!("translate CallExpression at Kotlin line 50");
    }
    fn instrumentation_can_add_an_extension_without_losing_deferred_results(&self) {
        let instrumentation = todo!("translate ObjectLiteralExpression at Kotlin line 82");
        todo!("translate CallExpression at Kotlin line 89").todo!("translate CallExpression at Kotlin line 91");
    }
    fn execution_waits_for_deferred_fields_when_the_request_requires_a_complete_result(&self) {
        let started = CompletableDeferred::new();
        let release = CompletableDeferred::new();
        todo!("translate CallExpression at Kotlin line 126").todo!("translate CallExpression at Kotlin line 136");
    }
    fn requests_without_active_deferred_selections_return_a_complete_result(&self, query: String) {
        todo!("translate CallExpression at Kotlin line 160").todo!("translate CallExpression at Kotlin line 162");
    }
    fn initial_and_deferred_resolvers_use_the_configured_dispatcher(&self, incremental: bool) {
        Executors::todo!("translate CallExpression at Kotlin line 175")::as_coroutine_dispatcher()::todo!("translate CallExpression at Kotlin line 175");
    }
}
