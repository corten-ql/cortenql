// Draft only. Source core/engine/runtime/src/main/kotlin/viaduct/engine/runtime/execution/AccessCheckRunner.kt
use std::collections::{HashMap, HashSet};
use vd_shared_dataloader::next_tick_dispatcher::undispatched_start_if_running;
use vd_shared_deferred::thread_local_coroutine_context_manager::thread_local_coroutine_context;
use vd_engine_api::checker_result::CheckerResult;
use vd_engine_api::engine_execution_context::EngineExecutionContext;
use vd_engine_api::engine_object_data::EngineObjectData;
use vd_engine_api::checker_result::combine;
use vd_engine_api::checker_executor::CheckerExecutor;
use vd_engine_api::coroutine_interop::CoroutineInterop;
use crate::checker_dispatcher::CheckerDispatcher;
use crate::checker_sync_engine_object_data::CheckerSyncEngineObjectData;
use crate::engine_object_data_factory::EngineObjectDataFactory;
use crate::field_resolution_result::FieldResolutionResult;
use crate::object_engine_result_impl::ObjectEngineResultImpl;
use crate::value::Value;
use vd_shared_utils::if_debug::if_debug;
use vd_shared_utils::logger_property::logger;

// Kotlin line 32
pub struct AccessCheckRunner {
    coroutine_interop: CoroutineInterop,
}

impl AccessCheckRunner {
    pub fn new(coroutine_interop: CoroutineInterop) -> Self {
        Self { coroutine_interop }
    }

    pub fn field_check(&self, parameters: ExecutionParameters, data_fetching_environment_supplier: Supplier<DataFetchingEnvironment>) -> Value<Option<CheckerResult>> {
        let engine_execution_context = parameters.engine_execution_context;
        let field = todo!("translate CallExpression at Kotlin line 60");
        let field_name = field.field_name;
        let parent_type_name = parameters.execution_step_info.object_type.name;
        let checker_dispatcher = engine_execution_context.dispatcher_registry.get_field_checker_dispatcher(parent_type_name, field_name).unwrap_or_else(|| return Value::null_value);
        return execute_checker(parameters, data_fetching_environment_supplier, checker_dispatcher, parameters.current_object_engine_result, parameters.execution_step_info.arguments, CheckerExecutor::checker_type::field);
    }

    pub fn type_check(&self, parameters: ExecutionParameters, data_fetching_environment_supplier: Supplier<DataFetchingEnvironment>, object_engine_result: ObjectEngineResultImpl, field_resolution_result: FieldResolutionResult, field_resolver: FieldResolver) -> Value<Option<CheckerResult>> {
        let field = todo!("translate CallExpression at Kotlin line 89");
        let engine_execution_context = parameters.engine_execution_context;
        let type_name = object_engine_result.type_.name;
        let checker_dispatcher = engine_execution_context.dispatcher_registry.get_type_checker_dispatcher(type_name).unwrap_or_else(|| return Value::null_value);
        let field_type_child_plans = field.field_type_child_plans.plans_for(object_engine_result.type_);
        let type_check_parameters = if field_type_child_plans.is_empty() {
            parameters;
        } else {
            parameters.with_query_plan_index(parameters.query_plan_index + field_type_child_plans.flatten_index());
        };
        if field_type_child_plans.is_not_empty() {
            let env = data_fetching_environment_supplier.get();
            field_type_child_plans.todo!("translate CallExpression at Kotlin line 110");
        };
        return execute_checker(type_check_parameters, data_fetching_environment_supplier, checker_dispatcher, object_engine_result, HashMap::new(), CheckerExecutor::checker_type::type_);
    }

    pub fn combine_with_type_check(&self, parameters: ExecutionParameters, data_fetching_environment_supplier: Supplier<DataFetchingEnvironment>, field_checker_result_value: Value<Option<CheckerResult>>, field_type: GraphQLOutputType, field_resolution_result_value: Value<FieldResolutionResult>, field_resolver: FieldResolver) -> Value<Option<CheckerResult>> {
        todo!("translate CallExpression at Kotlin line 150");
        if todo!("translate IsExpression at Kotlin line 152") || (todo!("translate IsExpression at Kotlin line 153") && parameters.engine_execution_context.dispatcher_registry.get_type_checker_dispatcher(field_type.name) == None) {
            return field_checker_result_value;
        };
        return field_resolution_result_value.todo!("translate CallExpression at Kotlin line 158");
    }

    fn execute_checker(&self, parameters: ExecutionParameters, data_fetching_environment_supplier: Supplier<DataFetchingEnvironment>, dispatcher: CheckerDispatcher, object_engine_result: ObjectEngineResultImpl, arguments: HashMap<String, Option<KotlinAny>>, checker_type: CheckerType) -> Value<Option<CheckerResult>> {
        let data_fetching_environment = data_fetching_environment_supplier.get();
        let base_execution_context = parameters.engine_execution_context.copy(data_fetching_environment);
        let object_data_factories = checker_object_data_factories(parameters, dispatcher, object_engine_result, arguments, base_execution_context, data_fetching_environment);
        let materializing_executor = MaterializingCheckerExecutor::new(dispatcher, object_data_factories);
        let instrumented_executor = parameters.instrumentation.instrument_access_check(materializing_executor, data_fetching_environment, InstrumentationExecutionStrategyParameters::new(parameters.execution_context_with_local_context, parameters.gj_parameters), parameters.execution_context.instrumentation_state);
        let deferred = self.coroutine_interop.todo!("translate CallExpression at Kotlin line 217");
        return Value::from_deferred(deferred);
    }

    fn checker_object_data_factories(&self, parameters: ExecutionParameters, dispatcher: CheckerDispatcher, object_engine_result: ObjectEngineResultImpl, arguments: HashMap<String, Option<KotlinAny>>, base_execution_context: EngineExecutionContext, data_fetching_environment: DataFetchingEnvironment) -> HashMap<String, EngineObjectDataFactory> {
        return dispatcher.required_selection_sets.todo!("translate CallExpression at Kotlin line 271");
    }
}

pub struct AccessCheckRunner_Companion {
    log: Inferred,
    no_prematerialized_data: Inferred,
}

impl AccessCheckRunner_Companion {
    pub fn new() -> Self {
        Self { log: todo!("derive property at Kotlin line 39"), no_prematerialized_data: HashMap::new() }
    }
}

pub struct AccessCheckRunner_MaterializingCheckerExecutor {
    dispatcher: CheckerDispatcher,
    object_data_factories: HashMap<String, EngineObjectDataFactory>,
}

impl AccessCheckRunner_MaterializingCheckerExecutor {
    pub fn new(dispatcher: CheckerDispatcher, object_data_factories: HashMap<String, EngineObjectDataFactory>) -> Self {
        Self { dispatcher, object_data_factories }
    }

    pub async fn execute(&self, arguments: HashMap<String, Option<KotlinAny>>, object_data_map: HashMap<String, Sync>, context: EngineExecutionContext, checker_type: CheckerType) -> CheckerResult { self.dispatcher.execute(arguments, self.object_data_factories, context, checker_type) }
}
