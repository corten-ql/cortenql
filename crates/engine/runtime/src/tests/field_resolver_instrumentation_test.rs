// Draft only. Source core/engine/runtime/src/test/kotlin/viaduct/engine/runtime/execution/FieldResolverInstrumentationTest.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::checker_result::CheckerResult;
use vd_engine_api::checker_result_context::CheckerResultContext;
use vd_engine_api::engine_execution_context::EngineExecutionContext;
use vd_engine_api::engine_object_data::EngineObjectData;
use vd_engine_api::engine_selection_set::EngineSelectionSet;
use vd_engine_api::required_selection_set::RequiredSelectionSet;
use vd_engine_api::resolver_metadata::ResolverMetadata;
use vd_engine_api::instrument_node_fetching_parameters::InstrumentNodeFetchingParameters;
use vd_engine_api::viaduct_modern_gj_instrumentation::ViaductModernGJInstrumentation;
use vd_engine_api::resolver_instrumentation_context::ResolverInstrumentationContext;
use vd_engine_api::tests::mocks::create_engine_object_data;
use vd_engine_api::checker_executor::CheckerExecutor;
use crate::checker_dispatcher::CheckerDispatcher;
use crate::dispatcher_registry::DispatcherRegistry;
use crate::engine_object_data_factory::EngineObjectDataFactory;
use crate::node_engine_object_data_impl::NodeEngineObjectDataImpl;
use crate::node_resolver_dispatcher::NodeResolverDispatcher;

// Kotlin line 52
pub struct FieldResolverInstrumentationTest {

}

impl FieldResolverInstrumentationTest {
    pub fn new() -> Self {
        Self {  }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FieldResolverInstrumentationTest_CompletionOrder {
    CHECKER_FIRST,
    FETCHER_FIRST
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FieldResolverInstrumentationTest_CompletionOutcome {
    SUCCESS,
    CHECKER_FAILURE,
    BOTH_FAIL
}

pub struct FieldResolverInstrumentationTest_FieldFetchingInstrumentationTest {
    user_sdl: String,
    user_resolvers: Inferred,
}

impl FieldResolverInstrumentationTest_FieldFetchingInstrumentationTest {
    pub fn new() -> Self {
        Self { user_sdl: todo!("translate StringTemplateExpression at Kotlin line 66").trim_indent(), user_resolvers: map_of(todo!("translate BinaryExpression at Kotlin line 72"), todo!("translate BinaryExpression at Kotlin line 73")) }
    }

    fn field_instrumentation(&self, target_path: String, on_completed: Box<dyn Fn(Option<KotlinAny>, Option<KotlinError>) -> ()>) -> Inferred { todo!("translate ObjectLiteralExpression at Kotlin line 82") }

    fn checker_dispatcher(&self, block: Box<dyn Fn() -> CheckerResult>) -> CheckerDispatcher {
        let mut dispatcher = todo!("translate ObjectLiteralExpression at Kotlin line 100");
        dispatcher.executor = todo!("translate ObjectLiteralExpression at Kotlin line 112");
        return dispatcher;
    }

    fn checker_error(&self, failure: KotlinError) -> Inferred { todo!("translate ObjectLiteralExpression at Kotlin line 127") }

    fn failing_checker(&self, message: String) -> Inferred { todo!("translate CallExpression at Kotlin line 135") }

    pub fn asynchronous_nested_object_completes_with_partial_failure(&self, incremental: bool) { todo!("translate CallExpression at Kotlin line 141") }

    pub fn asynchronous_completion_preserves_ordering_and_error_precedence(&self, order: CompletionOrder, outcome: CompletionOutcome) { todo!("translate CallExpression at Kotlin line 193") }

    pub fn sequential_field_checks_gate_fetcher_and_complete_instrumentation_once(&self, operation: String, denied: bool) { todo!("translate CallExpression at Kotlin line 265") }

    pub fn on_completed_called_once_when_data_fetcher_failed(&self) {
        todo!("translate CallExpression at Kotlin line 315");
    }

    pub fn on_completed_called_after_type_checker_complete(&self) {
        todo!("translate CallExpression at Kotlin line 335");
    }

    pub fn on_completed_called_exactly_once_when_field_checker_failed(&self) {
        todo!("translate CallExpression at Kotlin line 387");
    }

    pub fn on_completed_receives_field_check_error(&self) {
        todo!("translate CallExpression at Kotlin line 414");
    }

    pub fn on_completed_receives_type_check_error(&self) {
        todo!("translate CallExpression at Kotlin line 440");
    }

    pub fn on_completed_receives_data_fetcher_error_when_both_fail(&self) {
        todo!("translate CallExpression at Kotlin line 466");
    }
}

pub struct FieldResolverInstrumentationTest_NodeFetchingInstrumentationTest {
    sdl: String,
}

impl FieldResolverInstrumentationTest_NodeFetchingInstrumentationTest {
    pub fn new() -> Self {
        Self { sdl: todo!("translate StringTemplateExpression at Kotlin line 494").trim_indent() }
    }

    fn node_instrumentation(&self, on_begin_fetching: Box<dyn Fn(InstrumentNodeFetchingParameters) -> ()>, on_completed: Box<dyn Fn(Option<KotlinAny>, Option<KotlinError>) -> ()>) -> Inferred { todo!("translate ObjectLiteralExpression at Kotlin line 502") }

    fn build_dispatcher_registry(&self, resolver_name: String, resolve_block: Box<dyn Fn(String, EngineExecutionContext) -> EngineObjectData>) -> DispatcherRegistry {
        let node_res = todo!("translate ObjectLiteralExpression at Kotlin line 523");
        return DispatcherRegistry::Impl::new(HashMap::new(), map_of(todo!("translate BinaryExpression at Kotlin line 537")), HashMap::new(), HashMap::new());
    }

    pub fn begin_node_fetching_called_with_correct_resolver_metadata(&self) {
        todo!("translate CallExpression at Kotlin line 546");
    }

    pub fn begin_node_fetching_on_completed_receives_error_when_node_resolver_fails(&self) {
        todo!("translate CallExpression at Kotlin line 584");
    }
}
