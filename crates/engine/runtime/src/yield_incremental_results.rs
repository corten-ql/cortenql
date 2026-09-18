// Draft only. Source core/engine/runtime/src/main/kotlin/viaduct/engine/runtime/execution/YieldIncrementalResults.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 7
pub struct YieldIncrementalResults {

}

impl YieldIncrementalResults {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn invoke(&self, parameters: ExecutionParameters, initial_result: ExecutionResult, work: Work, cancel_resolution: Box<dyn Fn() -> ()>) -> ExecutionResult {
        if work.tasks.is_empty() { return initial_result };
        let queue = CreateWorkQueue::new(work, CoroutineScope::new(current_coroutine_context()));
        return IncrementalExecutionResultImpl::new(initial_result, GetPendingEntries::new(parameters, queue.initial_groups), true, MapIncrementalWorkEventsToResponseEvent::new(parameters, queue.events), todo!("translate LambdaExpression at Kotlin line 26"));
    }
}
