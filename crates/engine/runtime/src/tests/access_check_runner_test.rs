// Draft only. Source core/engine/runtime/src/test/kotlin/viaduct/engine/runtime/execution/AccessCheckRunnerTest.kt
use std::collections::{HashMap, HashSet};
use vd_shared_dataloader::next_tick_dispatcher::NextTickDispatcher;
use vd_shared_dataloader::next_tick_dispatcher::next_tick;
use vd_shared_deferred::thread_local_coroutine_context_manager::ThreadLocalCoroutineContextManager;
use vd_shared_deferred::thread_local_coroutine_context_manager::thread_local_coroutine_context;
use vd_engine_api::checker_result::CheckerResult;
use vd_engine_api::checker_result_context::CheckerResultContext;
use vd_engine_api::engine_execution_context::EngineExecutionContext;
use vd_engine_api::engine_object_data::EngineObjectData;
use vd_engine_api::required_selection_set::RequiredSelectionSet;
use vd_engine_api::viaduct_modern_gj_instrumentation::ViaductModernGJInstrumentation;
use vd_engine_api::tests::mocks::MockSchema;
use vd_engine_api::tests::mocks::create_engine_selection_set;
use vd_engine_api::tests::mocks::create_rss;
use vd_engine_api::checker_executor::CheckerExecutor;
use crate::checker_dispatcher::CheckerDispatcher;
use crate::checker_dispatcher_impl::CheckerDispatcherImpl;
use crate::dispatcher_registry::DispatcherRegistry;
use crate::engine_execution_context_impl::EngineExecutionContextImpl;
use crate::engine_object_data_factory::EngineObjectDataFactory;
use crate::field_resolution_result::FieldResolutionResult;
use vd_engine_api::query_plan_execution_condition::QueryPlanExecutionCondition;
use crate::value::Value;
use crate::tests::context_mocks::ContextMocks;
use crate::tests::object_engine_result_test_helpers::object_engine_result;
use vd_shared_graphql::parsed_selections::ParsedSelections;

// Kotlin line 70
pub struct AccessCheckRunnerTest {
    pub runner: Inferred,
    empty_foo_selection_set: Inferred,
    pub mock_supplier: Inferred,
    pub mock_data_fetching_environment: Inferred,
}

impl AccessCheckRunnerTest {
    pub fn new() -> Self {
        Self { runner: AccessCheckRunner::new(DefaultCoroutineInterop), empty_foo_selection_set: create_engine_selection_set(ParsedSelections::empty("Foo".to_owned()), MockSchema::mk("type Foo { id: ID }".to_owned()), HashMap::new()), mock_supplier: mockk(), mock_data_fetching_environment: mockk() }
    }

    pub fn set_up(&self) {
        todo!("translate BinaryExpression at Kotlin line 84");
    }

    pub fn synchronous_checks_finish_inline_before_the_next_tick(&self, checker_type: CheckerType) -> Inferred { todo!("translate CallExpression at Kotlin line 90") }

    pub fn checks_outside_next_tick_dispatcher_keep_their_scheduled_start(&self, checker_type: CheckerType) -> Inferred { todo!("translate CallExpression at Kotlin line 125") }

    pub fn suspended_checks_let_siblings_run_and_resume_on_their_dispatcher(&self, checker_type: CheckerType) -> Inferred { todo!("translate CallExpression at Kotlin line 146") }

    pub fn inline_checker_failures_stay_in_the_result_and_leave_siblings_active(&self, checker_type: CheckerType) -> Inferred { todo!("translate CallExpression at Kotlin line 185") }

    pub fn cancelling_a_suspended_checker_cleans_it_up_without_cancelling_siblings(&self, checker_type: CheckerType) -> Inferred { todo!("translate CallExpression at Kotlin line 204") }

    pub fn already_cancelled_parents_do_not_execute_checker_side_effects(&self, checker_type: CheckerType) -> Inferred { todo!("translate CallExpression at Kotlin line 236") }

    fn check(&self, checker_type: CheckerType, checker: CheckerExecutor) -> Value<Option<CheckerResult>> { todo!("translate WhenExpression at Kotlin line 266") }

    fn checker(&self, block: Box<dyn Fn(CheckerType) -> CheckerResult>) -> CheckerExecutor { todo!("translate ObjectLiteralExpression at Kotlin line 272") }

    pub fn field_check_no_checker(&self) { todo!("translate CallExpression at Kotlin line 283") }

    pub fn field_check_checker_passes(&self) { todo!("translate CallExpression at Kotlin line 290") }

    pub fn field_check_checker_fails(&self) { todo!("translate CallExpression at Kotlin line 299") }

    pub fn field_check_skips_checker_rss_materialization_when_execution_condition_is_false(&self) { todo!("translate CallExpression at Kotlin line 310") }

    pub fn field_check_materializes_checker_data_inside_instrument_access_check(&self) { todo!("translate CallExpression at Kotlin line 349") }

    pub fn type_check_no_checker(&self) { todo!("translate CallExpression at Kotlin line 440") }

    pub fn type_check_checker_passes(&self) { todo!("translate CallExpression at Kotlin line 447") }

    pub fn type_check_checker_fails(&self) { todo!("translate CallExpression at Kotlin line 456") }

    pub fn combine_with_type_check_scalar_field(&self) {
        let result = self.runner.combine_with_type_check(create_mock_execution_parameters(mockk()), self.mock_supplier, Value::from_value(CheckerResult::success), mockk(), Value::from_value(mockk()), mockk());
        assert_eq!(Value::from_value(CheckerResult::success), result);
    }

    pub fn combine_with_type_check_no_type_check(&self) {
        let engine_execution_context = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 480");
        let result = self.runner.combine_with_type_check(create_mock_execution_parameters(engine_execution_context), self.mock_supplier, Value::from_value(CheckerResult::success), foo_object_type, Value::from_value(mockk()), mockk());
        assert_eq!(Value::from_value(CheckerResult::success), result);
    }

    pub fn combine_with_type_check_has_type_check(&self) { todo!("translate CallExpression at Kotlin line 496") }

    pub fn combine_with_type_check_has_type_check_but_raw_value_is_null(&self) { todo!("translate CallExpression at Kotlin line 528") }

    pub fn type_check_delegates_child_plan_launching_to_launch_query_plan(&self) { todo!("translate CallExpression at Kotlin line 555") }

    pub fn type_check_augments_parameters_before_launching_field_type_child_plans(&self) { todo!("translate CallExpression at Kotlin line 565") }

    async fn check_type_with_execution_condition(&self, execution_condition: QueryPlanExecutionCondition) -> bool {
        let mut child_plan_launched = false;
        let mock_child_plan = todo!("translate CallExpression at Kotlin line 636");
        let base_query_plan_index: QueryPlanIndex = QueryPlanIndex::empty();
        let override_query_plan_index = QueryPlanIndex::single(create_rss("Foo".to_owned(), "id".to_owned()).id, mock_child_plan);
        todo!("translate BinaryExpression at Kotlin line 644");
        let type_checks = map_of(todo!("translate BinaryExpression at Kotlin line 646"));
        let registry = DispatcherRegistry::Impl::new(HashMap::new(), HashMap::new(), HashMap::new(), type_checks);
        let engine_execution_context = todo!("translate CallExpression at Kotlin line 648");
        let oer = todo!("translate CallExpression at Kotlin line 658");
        let field_resolution_result = FieldResolutionResult::new(oer, vec![], ContextMocks::new()::local_context, HashMap::new(), None);
        let params = todo!("translate CallExpression at Kotlin line 669");
        let field_resolver = FieldResolver::new(self.runner, DefaultCoroutineInterop);
        let result = self.runner.type_check(params, self.mock_supplier, oer, field_resolution_result, field_resolver);
        result.await_();
        return child_plan_launched;
    }

    fn check_type(&self, checker: Option<CheckerExecutor>) -> Value<Option<CheckerResult>> {
        let checker_dispatchers = if checker != None { map_of(todo!("translate BinaryExpression at Kotlin line 716")) } else { HashMap::new() };
        let registry = DispatcherRegistry::Impl::new(HashMap::new(), HashMap::new(), HashMap::new(), checker_dispatchers);
        let engine_execution_context = todo!("translate CallExpression at Kotlin line 718");
        let oer = todo!("translate CallExpression at Kotlin line 728");
        let params = create_mock_execution_parameters(engine_execution_context);
        return self.runner.type_check(params, self.mock_supplier, oer, mockk(), mockk());
    }

    fn check_field(&self, checker: Option<CheckerExecutor>, fail_if_selection_set_materialized: bool) -> Value<Option<CheckerResult>> {
        let exec = AccessCheckRunner::new(DefaultCoroutineInterop);
        let checker_dispatchers = if checker != None { map_of(todo!("translate BinaryExpression at Kotlin line 747")) } else { HashMap::new() };
        let registry = DispatcherRegistry::Impl::new(HashMap::new(), HashMap::new(), checker_dispatchers, HashMap::new());
        let context = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 749");
        let params = create_mock_execution_parameters(context);
        todo!("translate BinaryExpression at Kotlin line 769");
        todo!("translate BinaryExpression at Kotlin line 773");
        todo!("translate BinaryExpression at Kotlin line 778");
        let data_fetching_environment_provider = todo!("translate CallExpression at Kotlin line 782");
        return exec.field_check(params, data_fetching_environment_provider);
    }

    fn create_mock_execution_parameters(&self, engine_execution_context: Option<EngineExecutionContextImpl>) -> ExecutionParameters {
        return todo!("translate CallExpression at Kotlin line 789");
    }

    fn field_type_child_plans_for(&self, entries: (GraphQLObjectType, Vec<QueryPlan>)) -> FieldTypeChildPlans {
        let plans_by_type = entries.to_map();
        return todo!("translate CallExpression at Kotlin line 826");
    }

    fn create_mock_constants(&self) -> Constants {
        let execution_context = todo!("translate CallExpression at Kotlin line 830");
        return ExecutionParameters::Constants::new(execution_context, mockk(true), todo!("translate LambdaExpression at Kotlin line 836"), EmptyCoroutineContext, mockk());
    }

    fn stub_copy_with_any_query_plan_index(&self, parameters: ExecutionParameters, result: ExecutionParameters) {
        todo!("translate BinaryExpression at Kotlin line 846");
    }
}

pub struct AccessCheckRunnerTest_Companion {
    error_checker_result: Inferred,
    foo_object_type: Inferred,
    success_checker_executor: Inferred,
    error_checker_executor: Inferred,
}

impl AccessCheckRunnerTest_Companion {
    pub fn new() -> Self {
        Self { error_checker_result: todo!("translate ObjectLiteralExpression at Kotlin line 870"), foo_object_type: todo!("translate CallExpression at Kotlin line 878"), success_checker_executor: todo!("translate ObjectLiteralExpression at Kotlin line 879"), error_checker_executor: todo!("translate ObjectLiteralExpression at Kotlin line 892") }
    }
}
