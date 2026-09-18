// Draft only. Source core/engine/runtime/src/main/kotlin/viaduct/engine/runtime/execution/ExecuteRootSelectionSet.kt
use std::collections::{HashMap, HashSet};
use crate::request_scope_cancellation_exception::RequestScopeCancellationException;
use vd_shared_utils::if_debug::if_debug;
use vd_shared_utils::logger_property::logger;

// Kotlin line 21
pub trait ExecuteRootSelectionSet {
    async fn invoke(&self, parameters: ExecutionParameters, execution_mode: ExecutionMode) -> ExecutionResult;
}

pub struct ExecuteRootSelectionSet_Companion {

}

impl ExecuteRootSelectionSet_Companion {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn invoke(&self, field_resolver: FieldResolver) -> ExecuteRootSelectionSet { ExecuteRootSelectionSetImpl::new(field_resolver) }

    pub async fn build_execution_results(&self, parameters: ExecutionParameters, field_completion_result: Result<FieldCompletionResult>, errors: Vec<GraphQLError>, cancel_resolution: Box<dyn Fn() -> ()>) -> ExecutionResult {
        let original = build_execution_result(field_completion_result, errors);
        let original_work = todo!("translate SafeQualifiedExpression at Kotlin line 41").unwrap_or_else(|| Work::empty);
        let incremental_execution_enabled = parameters.engine_execution_context.incremental_execution_enabled;
        if !incremental_execution_enabled {
            todo!("translate CallExpression at Kotlin line 44");
        };
        if original_work.tasks.is_empty() { return original };
        let completed = parameters.instrumentation.instrument_execution_group_result(original, InstrumentationExecutionStrategyParameters::new(parameters.execution_context_with_local_context, parameters.gj_parameters), parameters.execution_context.instrumentation_state).to_execution_group_result(original_work);
        let result = original.todo!("translate CallExpression at Kotlin line 52");
        let work = original_work.retain_for_data(original.get_data(), completed.data, parameters.path);
        return if completed.data == None || work.tasks.is_empty() {
            cancel_resolution();
            result;
        } else {
            YieldIncrementalResults::new(parameters, result, work, cancel_resolution);
        };
    }
}

// Kotlin line 64
pub struct ExecuteRootSelectionSetImpl {
    field_resolver: FieldResolver,
}

impl ExecuteRootSelectionSetImpl {
    pub fn new(field_resolver: FieldResolver) -> Self {
        Self { field_resolver }
    }

    pub async fn invoke(&self, parameters: ExecutionParameters, execution_mode: ExecutionMode) -> ExecutionResult {
        let object_type = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 75");
        let operation = parameters.execution_context.operation_definition;
        let resolution = CoroutineScope::new(current_coroutine_context())::todo!("translate CallExpression at Kotlin line 78");
        todo!("translate DestructuringDeclaration at Kotlin line 88");
        log.todo!("translate CallExpression at Kotlin line 93");
        todo!("translate DestructuringDeclaration at Kotlin line 96");
        log.todo!("translate CallExpression at Kotlin line 102");
        return result;
    }
}

pub struct ExecuteRootSelectionSetImpl_Companion {
    log: Inferred,
}

impl ExecuteRootSelectionSetImpl_Companion {
    pub fn new() -> Self {
        Self { log: todo!("derive property at Kotlin line 68") }
    }
}
