// Draft only. Source core/engine/runtime/src/main/kotlin/viaduct/engine/runtime/execution/ExecutionSession.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::incremental_execution_result::IncrementalExecutionResult;
use vd_engine_api::i_viaduct_instrumentation::IncrementalExecutionInstrumentationContext;
use vd_engine_api::coroutine_interop::CoroutineInterop;

// Kotlin line 23
pub struct ExecutionSession {
    begin_incremental_execution: Box<dyn Fn() -> Option<IncrementalExecutionInstrumentationContext>>,
    observer: Option<IncrementalExecutionInstrumentationContext>,
    pub initial_result: Inferred,
    pub completion: Inferred,
    cancellation: Inferred,
    updates: Inferred,
}

impl ExecutionSession {
    pub fn new(begin_incremental_execution: Box<dyn Fn() -> Option<IncrementalExecutionInstrumentationContext>>) -> Self {
        Self { begin_incremental_execution, observer: None, initial_result: CompletableFuture::new(), completion: CompletableFuture::new(), cancellation: CompletableFuture::new(), updates: Channel::new(Channel::unlimited) }
    }

    pub fn start(&self, coroutine_interop: CoroutineInterop, context: CoroutineContext, execute: Box<dyn Fn(SupervisorScopeFactory) -> ExecutionResult>) {
        let started = AtomicBoolean::new();
        let mut producer = coroutine_interop.todo!("translate CallExpression at Kotlin line 52");
        self.cancellation.todo!("translate CallExpression at Kotlin line 83");
        self.initial_result.todo!("translate CallExpression at Kotlin line 84");
        producer.todo!("translate CallExpression at Kotlin line 87");
    }

    pub fn cancel(&self, cause: CancellationException) {
        self.updates.cancel(cause);
        self.cancellation.complete(Unit);
        self.initial_result.complete_exceptionally(cause);
    }

    async fn forward_incremental_result(&self, result: IncrementalExecutionResult) {
        let received_updates = self.updates.consume_as_flow();
        let continuation = todo!("translate CallExpression at Kotlin line 114");
        todo!("translate TryExpression at Kotlin line 121");
    }

    fn observe(&self, callback: Inferred) {
        todo!("translate TryExpression at Kotlin line 136");
    }
}
