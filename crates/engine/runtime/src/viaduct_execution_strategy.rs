// Draft only. Source core/engine/runtime/src/main/kotlin/viaduct/engine/runtime/execution/ViaductExecutionStrategy.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::viaduct_modern_gj_instrumentation::ViaductModernGJInstrumentation;
use vd_engine_api::coroutine_interop::CoroutineInterop;
use crate::engine_execution_context_impl::EngineExecutionContextImpl;
use crate::object_engine_result_impl::ObjectEngineResultImpl;
use crate::dispatcher_local_context::DispatcherLocalContext;

// Kotlin line 26
pub struct ViaductExecutionStrategy {
    pub data_fetcher_exception_handler: DataFetcherExceptionHandler,
    execution_parameters_factory: Factory,
    is_serial: bool,
    execute_root_selection_set: ExecuteRootSelectionSet,
    coroutine_interop: CoroutineInterop,
    pub airbnb_bypass_policy_check_during_completion: bool,
    field_completer: Inferred,
}

impl ViaductExecutionStrategy {
    pub fn new(data_fetcher_exception_handler: DataFetcherExceptionHandler, execution_parameters_factory: Factory, is_serial: bool, execute_root_selection_set: ExecuteRootSelectionSet, coroutine_interop: CoroutineInterop, airbnb_bypass_policy_check_during_completion: bool) -> Self {
        Self { data_fetcher_exception_handler, execution_parameters_factory, is_serial, execute_root_selection_set, coroutine_interop, airbnb_bypass_policy_check_during_completion, field_completer: FieldCompleter::new(data_fetcher_exception_handler, airbnb_bypass_policy_check_during_completion) }
    }

    pub fn execute(&self, execution_context: ExecutionContext, gj_parameters: ExecutionStrategyParameters) -> CompletableFuture<ExecutionResult> {
        return todo!("translate CallExpression at Kotlin line 186").todo!("translate CallExpression at Kotlin line 196").initial_result;
    }

    async fn execute_internal(&self, execution_context: ExecutionContext, gj_parameters: ExecutionStrategyParameters, supervisor_scope_factory: SupervisorScopeFactory) -> ExecutionResult {
        let parameters = create_execution_parameters(execution_context, gj_parameters, supervisor_scope_factory);
        let introspection_error = Introspection::check_introspection(parameters);
        return if introspection_error != None {
            ExecutionResult::new_execution_result()::add_error(introspection_error)::build();
        } else {
            execute_root_selection_set(parameters, if self.is_serial { ExecutionMode::serial } else { ExecutionMode::normal });
        };
    }

    async fn create_execution_parameters(&self, execution_context: ExecutionContext, gj_parameters: ExecutionStrategyParameters, supervisor_scope_factory: SupervisorScopeFactory) -> ExecutionParameters {
        let root_oer = create_root_object_engine_result(execution_context);
        let query_oer = create_query_engine_result(execution_context, root_oer);
        let engine_execution_context = execution_context.find_local_context_for_type();
        return self.execution_parameters_factory.from_execution_strategy_context_and_parameters(engine_execution_context, execution_context, gj_parameters, root_oer, query_oer, supervisor_scope_factory, self.field_completer);
    }

    fn create_root_object_engine_result(&self, execution_context: ExecutionContext) -> ObjectEngineResultImpl {
        let operation = execution_context.operation_definition.operation;
        let schema = execution_context.graph_ql_schema;
        return todo!("translate WhenExpression at Kotlin line 253");
    }

    fn create_query_engine_result(&self, execution_context: ExecutionContext, root_engine_result: ObjectEngineResultImpl) -> ObjectEngineResultImpl {
        let operation = execution_context.operation_definition.operation;
        let schema = execution_context.graph_ql_schema;
        return todo!("translate WhenExpression at Kotlin line 276");
    }
}

pub trait ViaductExecutionStrategy_Factory {
    fn create(&self, is_serial: bool) -> ViaductExecutionStrategy;
}

pub struct ViaductExecutionStrategy_Factory_Impl {
    data_fetcher_exception_handler: DataFetcherExceptionHandler,
    execution_parameters_factory: Factory,
    access_check_runner: AccessCheckRunner,
    coroutine_interop: CoroutineInterop,
    airbnb_bypass_policy_check_during_completion: bool,
}

impl ViaductExecutionStrategy_Factory_Impl {
    pub fn new(data_fetcher_exception_handler: DataFetcherExceptionHandler, execution_parameters_factory: Factory, access_check_runner: AccessCheckRunner, coroutine_interop: CoroutineInterop, airbnb_bypass_policy_check_during_completion: bool) -> Self {
        Self { data_fetcher_exception_handler, execution_parameters_factory, access_check_runner, coroutine_interop, airbnb_bypass_policy_check_during_completion }
    }

    pub fn create(&self, is_serial: bool) -> ViaductExecutionStrategy { ViaductExecutionStrategy::new(self.data_fetcher_exception_handler, self.execution_parameters_factory, is_serial, ExecuteRootSelectionSet::new(FieldResolver::new(self.access_check_runner, self.coroutine_interop)), self.coroutine_interop, self.airbnb_bypass_policy_check_during_completion) }
}

pub struct ViaductExecutionStrategy_Companion {

}

impl ViaductExecutionStrategy_Companion {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn build_execution_result(&self, field_completion_result: Result<FieldCompletionResult>, errors: Vec<GraphQLError>) -> ExecutionResult {
        let data = field_completion_result.todo!("translate CallExpression at Kotlin line 114").get_or_null();
        return ExecutionResult::new_execution_result()::data(data)::errors(errors)::build();
    }

    fn add_errors_to_execution_result(&self, errors: Vec<GraphQLError>, exception: KotlinError) {
        todo!("translate WhenExpression at Kotlin line 150");
    }
}
