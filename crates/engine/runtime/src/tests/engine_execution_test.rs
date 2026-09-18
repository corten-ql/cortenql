// Draft only. Source core/engine/runtime/src/test/kotlin/viaduct/engine/runtime/execution/EngineExecutionTest.kt
use std::collections::{HashMap, HashSet};
use vd_engine_wiring::engine_configuration::EngineConfiguration;
use vd_engine_api::execution_input::ExecutionInput;
use vd_engine_api::incremental_execution_result::IncrementalEntry;
use vd_engine_api::incremental_execution_result::IncrementalExecutionResult;
use vd_engine_api::viaduct_modern_gj_instrumentation::ViaductModernGJInstrumentation;
use vd_engine_api::tests::engine_test_module::EngineTestModule;
use vd_engine_api::tests::mocks::create_engine_object_data;
use vd_engine_api::tests::feature_test::feature_test_default;
use crate::composite_local_context::CompositeLocalContext;
use crate::dispatcher_local_context::DispatcherLocalContext;

// Kotlin line 55
pub struct EngineExecutionTest {

}

impl EngineExecutionTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn wrapper_executes_graphql_java_data_fetchers_on_the_configured_dispatcher(&self) {
        Executors::new_single_thread_executor()::as_coroutine_dispatcher()::todo!("translate CallExpression at Kotlin line 59");
    }

    pub fn nested_wrapper_execution_preserves_the_delegated_future_and_its_cancellation(&self) {
        let context = mockk();
        let expected_parameters = mockk();
        todo!("translate BinaryExpression at Kotlin line 93");
        let pending = CompletableFuture::new();
        let delegate = todo!("translate ObjectLiteralExpression at Kotlin line 95");
        let wrapper = WrappedCoroutineExecutionStrategy::new(delegate, DefaultCoroutineInterop);
        let result = wrapper.execute(context, expected_parameters);
        assert_same(pending, result);
        result.cancel(true);
        assert!(pending.is_cancelled);
    }

    pub fn wrapper_preserves_adapted_field_resolution_for_nested_objects(&self) {
        todo!("translate CallExpression at Kotlin line 116");
    }

    pub fn wrapper_supports_graphql_java_requests_without_a_viaduct_engine_context(&self) {
        todo!("translate CallExpression at Kotlin line 149");
    }

    pub fn completion_waits_for_the_current_group_while_a_later_group_is_pending(&self, with_type_name: bool, id_selection: IdSelection, mat_enabled: bool) {
        let slow = CompletableDeferred::new();
        let later = CompletableDeferred::new();
        let object_completion_started = CompletableDeferred::new();
        let slow_was_ready_at_fast_completion = AtomicReference::new();
        let instrumentation = todo!("translate ObjectLiteralExpression at Kotlin line 203");
        let uses_node_reference = todo!("translate BinaryExpression at Kotlin line 227");
        let node_interface = if uses_node_reference || id_selection == IdSelection::embedded_node { "implements Node".to_owned() } else { "".to_owned() };
        let id_definition = if id_selection == IdSelection::none { "".to_owned() } else { "id: ID!".to_owned() };
        todo!("translate CallExpression at Kotlin line 230").todo!("translate CallExpression at Kotlin line 256");
    }

    pub fn non_null_failure_waits_for_a_pending_sibling_on_operations_without_defer(&self, with_defer: bool, required_field: String, implements_node: bool) {
        let required_fetched = CompletableDeferred::new();
        let slow_started = CompletableDeferred::new();
        let object_completion_started = CompletableDeferred::new();
        let release = CompletableDeferred::new();
        let slow_was_pending_at_failure = AtomicReference::new();
        let instrumentation = todo!("translate ObjectLiteralExpression at Kotlin line 321");
        let node_interface = if implements_node { "implements Node".to_owned() } else { "".to_owned() };
        todo!("translate CallExpression at Kotlin line 366").todo!("translate CallExpression at Kotlin line 406");
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EngineExecutionTest_IdSelection {
    NONE,
    NODE_REFERENCE,
    NODE_WITH_RESOLVER,
    NODE_WITH_CHECKER,
    EMBEDDED_NODE,
    ORDINARY
}
