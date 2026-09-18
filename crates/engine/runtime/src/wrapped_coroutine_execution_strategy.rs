// Draft only. Source core/engine/runtime/src/main/kotlin/viaduct/engine/runtime/execution/WrappedCoroutineExecutionStrategy.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::viaduct_modern_gj_instrumentation::ViaductModernGJInstrumentation;
use vd_engine_api::coroutine_interop::CoroutineInterop;
use crate::engine_execution_context_impl::EngineExecutionContextImpl;
use crate::dispatcher_local_context::DispatcherLocalContext;

// Kotlin line 21
pub struct WrappedCoroutineExecutionStrategy {
    execution_strategy: ExecutionStrategy,
    coroutine_interop: CoroutineInterop,
    pub data_fetcher_exception_handler: DataFetcherExceptionHandler,
}

impl WrappedCoroutineExecutionStrategy {
    pub fn new(execution_strategy: ExecutionStrategy, coroutine_interop: CoroutineInterop, data_fetcher_exception_handler: DataFetcherExceptionHandler) -> Self {
        Self { execution_strategy, coroutine_interop, data_fetcher_exception_handler }
    }

    pub fn execute(&self, execution_context: ExecutionContext, parameters: ExecutionStrategyParameters) -> CompletableFuture<ExecutionResult> {
        if parameters.parent == None {
            if todo!("translate IsExpression at Kotlin line 40") { return self.execution_strategy.execute(execution_context, parameters) };
            return todo!("translate CallExpression at Kotlin line 41").todo!("translate CallExpression at Kotlin line 51").initial_result;
        };
        return self.execution_strategy.execute(execution_context, parameters);
    }

    pub fn resolve_field_with_info(&self, execution_context: ExecutionContext, parameters: ExecutionStrategyParameters) -> KotlinAny { if todo!("translate IsExpression at Kotlin line 65") {
        self.execution_strategy.resolve_field_with_info(execution_context, parameters);
    } else {
        todo!("translate SuperExpression at Kotlin line 68").resolve_field_with_info(execution_context, parameters);
    } }
}
