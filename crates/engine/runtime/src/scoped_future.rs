// Draft only. Source core/engine/runtime/src/main/kotlin/viaduct/engine/runtime/execution/ScopedFuture.kt
use std::collections::{HashMap, HashSet};
use vd_shared_deferred::thread_local_coroutine_context_manager::ThreadLocalCoroutineContextManager;
use vd_shared_deferred::thread_local_coroutine_context_manager::thread_local_coroutine_context;

// Kotlin line 18
pub fn scoped_future<T>(block: Inferred) -> CompletableFuture<T> { scoped_async(block).as_completable_future() }

// Kotlin line 26
pub fn scoped_async<T>(context: CoroutineContext, start: CoroutineStart, block: Inferred) -> Deferred<T> {
    let thread_local_context = thread_local_coroutine_context();
    let parent_job = SupervisorJob::new(todo!("translate PostfixExpression at Kotlin line 50"));
    let deferred = CoroutineScope::new(thread_local_context + parent_job)::async_(context, start, block);
    deferred.todo!("translate CallExpression at Kotlin line 52");
    return deferred;
}

// Kotlin line 56
pub async fn with_thread_local_coroutine_context<T>(receiver: CoroutineScope, block: Inferred) -> T {
    let job = SupervisorJob::new(todo!("translate PostfixExpression at Kotlin line 71"));
    let context_element = ThreadLocalCoroutineContextManager::ContextElement::new(job);
    todo!("translate TryExpression at Kotlin line 73");
}
