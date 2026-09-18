// Draft only. Source core/engine/api/src/main/kotlin/viaduct/engine/api/spi/CoroutineInterop.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 11
pub trait CoroutineInterop {
    fn enter_thread_local_coroutine_context<T>(&self, caller_context: CoroutineContext, block: Inferred) -> CompletableFuture<T>;
    fn enter_thread_local_coroutine_context<T>(&self, executor: Executor, caller_context: CoroutineContext, block: Inferred) -> CompletableFuture<T>;
    fn scoped_future<T>(&self, block: Inferred) -> CompletableFuture<T>;
    fn scoped_async<T>(&self, context: CoroutineContext, start: CoroutineStart, block: Inferred) -> Deferred<T>;
}
