// Draft only. Source core/engine/runtime/src/main/kotlin/viaduct/engine/runtime/execution/RequestScope.kt
use std::collections::{HashMap, HashSet};
use vd_shared_deferred::deferred_extensions::FatalCompletionCancellationException;
use vd_shared_deferred::thread_local_coroutine_context_manager::RequestParentJobContextElement;
use crate::request_scope_cancellation_exception::RequestScopeCancellationException;
use vd_shared_utils::logger_property::logger;

// Kotlin line 23
pub type SupervisorScopeFactory = Box<dyn Fn(CoroutineContext) -> CoroutineScope>;

// Kotlin line 26
pub struct RequestScope {
    log: Inferred,
}

impl RequestScope {
    pub fn new() -> Self {
        Self { log: todo!("derive property at Kotlin line 27") }
    }

    pub async fn invoke<T>(&self, isolated: bool, block: Inferred) -> T {
        let cc = current_coroutine_context();
        let existing_supervisor = todo!("translate SafeQualifiedExpression at Kotlin line 35");
        if !isolated && existing_supervisor != None {
            return execute_with_supervisor(existing_supervisor, block);
        };
        let supervisor = SupervisorJob::new(cc[Job]);
        return todo!("translate TryExpression at Kotlin line 40");
    }

    async fn execute_with_supervisor<T>(&self, supervisor_job: Job, block: Inferred) -> T {
        let cc = current_coroutine_context();
        cc.ensure_active();
        let ctx = cc + supervisor_job + RequestParentJobContextElement::new(supervisor_job) + todo!("translate CallExpression at Kotlin line 57");
        let execution = CoroutineScope::new(ctx)::todo!("translate CallExpression at Kotlin line 64");
        let cancellation_handle = todo!("translate SafeQualifiedExpression at Kotlin line 70");
        return todo!("translate TryExpression at Kotlin line 73");
    }
}
