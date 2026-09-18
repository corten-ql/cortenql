// Draft only. Source core/engine/runtime/src/main/kotlin/viaduct/engine/runtime/execution/DefaultCoroutineInterop.kt
use std::collections::{HashMap, HashSet};
use vd_shared_dataloader::next_tick_dispatcher::NextTickDispatcher;
use vd_engine_api::coroutine_interop::CoroutineInterop;
use crate::scoped_future::scoped_async;
use crate::scoped_future::scoped_future;
use crate::scoped_future::with_thread_local_coroutine_context;

// Kotlin line 19
pub struct DefaultCoroutineInterop {

}

impl DefaultCoroutineInterop {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn scoped_future<T>(&self, block: Inferred) -> CompletableFuture<T> { oss_scoped_future(block) }

    pub fn enter_thread_local_coroutine_context<T>(&self, caller_context: CoroutineContext, block: Inferred) -> CompletableFuture<T> { CoroutineScope::new(caller_context + NextTickDispatcher::new())::todo!("translate CallExpression at Kotlin line 26") }

    pub fn enter_thread_local_coroutine_context<T>(&self, executor: Executor, caller_context: CoroutineContext, block: Inferred) -> CompletableFuture<T> { CoroutineScope::new(caller_context + NextTickDispatcher::new(executor.as_coroutine_dispatcher()))::todo!("translate CallExpression at Kotlin line 37") }

    pub fn scoped_async<T>(&self, context: CoroutineContext, start: CoroutineStart, block: Inferred) -> Deferred<T> { oss_scoped_async(context, start, block) }
}
