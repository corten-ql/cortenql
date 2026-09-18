// Draft only. Source core/engine/runtime/src/test/kotlin/viaduct/engine/runtime/execution/ViaductExecutionStrategyTest.kt
use std::collections::{HashMap, HashSet};
use vd_shared_dataloader::internal_data_loader::BatchLoaderEnvironment;
use vd_shared_dataloader::internal_data_loader::InternalDataLoader;
use vd_shared_dataloader::internal_data_loader::MappedBatchLoadFn;
use vd_shared_dataloader::next_tick_dispatcher::NextTickDispatcher;
use vd_shared_deferred::deferred_extensions::as_deferred;
use vd_engine_api::checker_result::CheckerResult;
use vd_engine_api::checker_result_context::CheckerResultContext;
use vd_engine_api::incremental_execution_result::CompletedEntry;
use vd_engine_api::engine_execution_context::EngineExecutionContext;
use vd_engine_api::engine_object_data::EngineObjectData;
use vd_engine_api::incremental_execution_result::IncrementalEntry;
use vd_engine_api::incremental_execution_result::IncrementalExecutionResult;
use vd_engine_api::incremental_execution_result::PendingEntry;
use vd_engine_api::required_selection_set::RequiredSelectionSet;
use vd_engine_api::viaduct_modern_gj_instrumentation::ViaductModernGJInstrumentation;
use vd_engine_api::tests::mock_required_selection_set_registry::MockRequiredSelectionSetRegistry;
use vd_engine_api::tests::mocks::create_rss;
use vd_engine_api::checker_executor::CheckerExecutor;
use crate::checker_dispatcher::CheckerDispatcher;
use crate::engine_object_data_factory::EngineObjectDataFactory;
use crate::engine_result_local_context::EngineResultLocalContext;
use crate::request_scope_cancellation_exception::RequestScopeCancellationException;
use crate::dispatcher_local_context::DispatcherLocalContext;
use vd_shared_utils::logger_property::logger;

// Kotlin line 93
pub struct ViaductExecutionStrategyTest {
    pub next_tick_dispatcher: Inferred,
}

impl ViaductExecutionStrategyTest {
    pub fn new() -> Self {
// REVIEW excluded engine selector:         Self { next_tick_dispatcher: NextTickDispatcher::new(kotlinx.coroutines.new_single_thread_context("test-dispatcher".to_owned()), FlagManager::disabled) }
    }

    pub fn an_operation_without_defer_waits_for_sibling_fields_before_completing_object_fields(&self, root_type: String) {
        todo!("translate CallExpression at Kotlin line 137");
    }

    pub fn fatal_error_in_data_fetcher_crashes_request(&self) {
        todo!("translate CallExpression at Kotlin line 192");
    }

    pub fn pending_fatal_data_fetcher_future_cancels_request_and_sibling_future(&self) { todo!("translate CallExpression at Kotlin line 216") }

    pub fn instrumentation_failure_during_field_completion_is_contained_at_field_level(&self) {
        todo!("translate CallExpression at Kotlin line 412");
    }

    pub fn configures_engine_result_local_context(&self) {
        let mut ctx: Option<EngineResultLocalContext> = None;
        todo!("translate CallExpression at Kotlin line 475");
    }

    pub fn configures_engine_result_local_context_for_mutation_operations(&self) {
        let mut ctx: Option<EngineResultLocalContext> = None;
        todo!("translate CallExpression at Kotlin line 501");
    }

    pub fn still_allows_dataloader_batching(&self) {
        todo!("translate CallExpression at Kotlin line 532");
    }

    pub fn test_field_merging_with_no_arguments(&self) {
        todo!("translate CallExpression at Kotlin line 597");
    }

    pub fn test_field_merging_with_simple_arguments(&self) {
        todo!("translate CallExpression at Kotlin line 697");
    }

    pub fn test_field_merging_with_complex_argument_types(&self) {
        todo!("translate CallExpression at Kotlin line 799");
    }

    pub fn nested_lists_of_data_fetcher_result_are_handled_correctly(&self) {
        todo!("translate CallExpression at Kotlin line 980");
    }

    pub fn test_instrumentation_methods_are_called_and_callbacks_are_verified(&self) {
        todo!("translate CallExpression at Kotlin line 1102");
    }

    pub fn mutation_fields_are_resolved_serially(&self) {
        let count = 1_000;
        let counter = AtomicInteger::new(0);
        todo!("translate CallExpression at Kotlin line 1194");
    }

    pub fn query_root_and_namespaced_fields_are_not_forced_to_execute_serially(&self) {
        todo!("translate CallExpression at Kotlin line 1245");
    }

    pub fn root_mutation_fields_wait_for_each_previous_mutation_field_to_finish_before_dispatching_next_field(&self) {
        todo!("translate CallExpression at Kotlin line 1330");
    }

    pub fn root_mutation_field_does_not_execute_data_fetcher_when_field_checker_fails(&self) {
        todo!("translate CallExpression at Kotlin line 1372");
    }

    pub fn root_subscription_field_does_not_execute_data_fetcher_when_field_checker_fails(&self) {
        todo!("translate CallExpression at Kotlin line 1398");
    }

    pub fn namespaced_mutation_field_waits_for_previous_namespaced_mutation_field_to_finish_before_dispatching_next_field(&self) {
        todo!("translate CallExpression at Kotlin line 1424");
    }

    pub fn multiple_namespaced_and_root_mutation_fields_execute_serially_across_all_mutation_fields(&self) {
        todo!("translate CallExpression at Kotlin line 1469");
    }

    pub fn namespaced_mutation_field_does_not_execute_data_fetcher_when_field_checker_fails(&self) {
        todo!("translate CallExpression at Kotlin line 1560");
    }

    pub fn nested_namespaced_mutation_field_waits_for_previous_nested_namespaced_mutation_field_to_finish_before_dispatching_next_field(&self) {
        todo!("translate CallExpression at Kotlin line 1591");
    }

    pub fn checker_rss_rooted_on_mutation_namespace_keeps_mutation_fields_serial(&self) {
        todo!("translate CallExpression at Kotlin line 1640");
    }

    pub fn mutation_payload_fields_are_not_forced_to_execute_serially(&self) {
        todo!("translate CallExpression at Kotlin line 1706");
    }

    pub fn mutation_field_resolver_throws_an_exception(&self) {
        todo!("translate CallExpression at Kotlin line 1766");
    }

    pub fn request_completion_cleans_up_lingering_child_plan_jobs(&self) {
        todo!("translate CallExpression at Kotlin line 1789");
    }

    pub fn mutation_operation_throws_multiple_field_exceptions(&self) {
        todo!("translate CallExpression at Kotlin line 1858");
    }

    fn failing_checker(&self, error: KotlinError) -> CheckerDispatcher {
        let mut dispatcher = todo!("translate ObjectLiteralExpression at Kotlin line 1887");
        dispatcher.executor = todo!("translate ObjectLiteralExpression at Kotlin line 1906");
        return dispatcher;
    }

    fn checker_reading_rss(&self, rss_name: String, rss: RequiredSelectionSet, read_rss: Box<dyn Fn(EngineObjectData) -> ()>) -> CheckerDispatcher {
        let mut dispatcher = todo!("translate ObjectLiteralExpression at Kotlin line 1925");
        dispatcher.executor = todo!("translate ObjectLiteralExpression at Kotlin line 1940");
        return dispatcher;
    }

    async fn assert_field_checker_failure_skips_data_fetcher(&self, sdl: String, resolvers: HashMap<String, HashMap<String, DataFetcher<KotlinAny>>>, query: String, field_coordinate: (String, String), expected_data: HashMap<String, Option<KotlinAny>>, data_fetcher_invoked: Box<dyn Fn() -> bool>) {
        let check_error = IllegalAccessException::new("permission denied".to_owned());
        let result = execute_viaduct_modern_graph_ql(sdl, resolvers, query, map_of(todo!("translate BinaryExpression at Kotlin line 1971")));
        assert_eq!(expected_data, result.get_data());
        assert_eq!(1, result.errors.len());
        assert!(result.errors.single().message.contains(todo!("translate PostfixExpression at Kotlin line 1976")));
        assert!(!data_fetcher_invoked(), todo!("translate StringTemplateExpression at Kotlin line 1979"));
    }

    fn namespace_data_fetcher(&self) -> DataFetcher<HashMap<String, Option<KotlinAny>>> { todo!("translate CallExpression at Kotlin line 1983") }
}

pub struct ViaductExecutionStrategyTest_Companion {
    log: Inferred,
}

impl ViaductExecutionStrategyTest_Companion {
    pub fn new() -> Self {
        Self { log: todo!("derive property at Kotlin line 114") }
    }
}

pub struct ViaductExecutionStrategyTest_NamedCompletionException {
    pub cause: KotlinError,
}

impl ViaductExecutionStrategyTest_NamedCompletionException {
    pub fn new(cause: KotlinError) -> Self {
        Self { cause }
    }
}

pub struct ViaductExecutionStrategyTest_WrapperCompatibilityTests {

}

impl ViaductExecutionStrategyTest_WrapperCompatibilityTests {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn independently_cancelled_resolver_settles_field_and_preserves_sibling_result(&self) { todo!("translate CallExpression at Kotlin line 255") }

    pub fn ordinary_wrapped_resolver_failures_remain_field_errors(&self) { todo!("translate CallExpression at Kotlin line 283") }

    pub fn wrapped_fatal_resolver_futures_cancel_request_and_pending_sibling(&self) { todo!("translate CallExpression at Kotlin line 317") }

    pub fn resolver_recovery_before_returning_its_future_still_handles_wrapped_fatal_failures(&self) { todo!("translate CallExpression at Kotlin line 357") }

    pub fn adapter_preserves_wrapper_types_and_messages_for_deferred_recovery(&self) { todo!("translate CallExpression at Kotlin line 386") }
}

pub struct ViaductExecutionStrategyTest_OrderedFetcherProbe {
    phase: Inferred,
    next_phase: i32,
    ordering_violations: Inferred,
    events: Inferred,
}

impl ViaductExecutionStrategyTest_OrderedFetcherProbe {
    pub fn new() -> Self {
        Self { phase: AtomicInteger::new(0), next_phase: 0, ordering_violations: CopyOnWriteArrayList::new(), events: CopyOnWriteArrayList::new() }
    }

    pub fn deferred_field(&self, name: String, result: CompletableFuture<i32>, started: Option<CompletableDeferred<()>>) -> DataFetcher<KotlinAny> {
        let start_phase = todo!("translate PostfixExpression at Kotlin line 1996");
        let end_phase = todo!("translate PostfixExpression at Kotlin line 1997");
        return todo!("translate CallExpression at Kotlin line 1998");
    }

    pub fn immediate_field(&self, name: String, value: i32, started: Option<CompletableDeferred<()>>) -> DataFetcher<KotlinAny> {
        let start_phase = todo!("translate PostfixExpression at Kotlin line 2012");
        let end_phase = todo!("translate PostfixExpression at Kotlin line 2013");
        return todo!("translate CallExpression at Kotlin line 2014");
    }

    pub fn assert_no_violations(&self) {
        assert_eq!(vec![], self.ordering_violations.to_list());
    }

    pub fn assert_events(&self, expected_events: String) {
        assert_eq!(expected_events.to_list(), self.events.to_list());
    }

    fn mark(&self, expected_phase: i32, label: String, started: Option<CompletableDeferred<()>>) {
        let actual = self.phase.get();
        if !self.phase.compare_and_set(expected_phase, expected_phase + 1) {
            self.ordering_violations.add(format!("{} observed phase {}, expected {}", label, actual, expected_phase));
        };
        self.events.add(label);
        todo!("translate SafeQualifiedExpression at Kotlin line 2039");
    }
}

pub struct ViaductExecutionStrategyTest_RootSelectionSetTests {
    schema: Inferred,
}

impl ViaductExecutionStrategyTest_RootSelectionSetTests {
    pub fn new() -> Self {
        Self { schema: create_schema("type Query { value: Int } type Mutation { value: Int }".to_owned(), map_of(todo!("translate BinaryExpression at Kotlin line 2049"), todo!("translate BinaryExpression at Kotlin line 2050"))) }
    }

    pub fn root_execution_receives_the_operation_mode_and_cleans_up_its_request(&self) -> Inferred { vec![false, true].todo!("translate CallExpression at Kotlin line 2056") }

    pub fn initial_response_is_available_while_deferred_work_is_still_running(&self) { todo!("translate CallExpression at Kotlin line 2090") }

    pub fn cancelling_an_uncollected_initial_response_cleans_up_deferred_execution(&self) { todo!("translate CallExpression at Kotlin line 2141") }

    pub fn initial_execution_and_deferred_updates_use_the_configured_dispatcher(&self) { todo!("translate CallExpression at Kotlin line 2189") }

    fn graph_ql(&self, root: ExecuteRootSelectionSet) -> GraphQL {
        todo!("translate NamedFunction at Kotlin line 2232");
        return GraphQL::new_graph_ql(self.schema.schema)::query_execution_strategy(strategy(false))::mutation_execution_strategy(strategy(true))::build();
    }
}

pub struct ViaductExecutionStrategyTest_FieldCompletionInstrumentationTest {
    sdl: String,
}

impl ViaductExecutionStrategyTest_FieldCompletionInstrumentationTest {
    pub fn new() -> Self {
        Self { sdl: "type Query { field: String }".to_owned() }
    }

    fn completion_instrumentation(&self, on_completed: Box<dyn Fn(Option<KotlinAny>, Option<KotlinError>) -> ()>) -> ViaductModernGJInstrumentation { todo!("translate ObjectLiteralExpression at Kotlin line 2251") }

    pub fn begin_field_completion_on_completed_receives_null_throwable_when_field_resolves_successfully(&self) {
        todo!("translate CallExpression at Kotlin line 2270");
    }

    pub fn begin_field_completion_on_completed_receives_throwable_when_resolver_throws(&self) {
        todo!("translate CallExpression at Kotlin line 2291");
    }

    pub fn begin_field_completion_on_completed_receives_checker_throwable_when_access_check_fails(&self) {
        todo!("translate CallExpression at Kotlin line 2307");
    }
}
