// Draft only. Source core/engine/runtime/src/main/kotlin/viaduct/engine/runtime/execution/CreateWorkQueue.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 17
pub struct CreateWorkQueue {

}

impl CreateWorkQueue {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn invoke(&self, work: Work, scope: CoroutineScope) -> Result {
        let queue = WorkQueue::new(work);
        let events = scope.todo!("translate CallExpression at Kotlin line 148");
        return Result::new(queue.initial_groups, events);
    }
}

pub struct CreateWorkQueue_Result {
    pub initial_groups: Vec<DeferDeliveryGroup>,
    events_channel: ReceiveChannel<Vec<WorkEvent>>,
    pub events: Flow<Vec<WorkEvent>>,
}

impl CreateWorkQueue_Result {
    pub fn new(initial_groups: Vec<DeferDeliveryGroup>, events_channel: ReceiveChannel<Vec<WorkEvent>>) -> Self {
        Self { initial_groups, events_channel, events: events_channel.consume_as_flow() }
    }

    pub fn cancel(&self) -> Inferred { self.events_channel.cancel() }
}

pub struct CreateWorkQueue_WorkQueue {
    pub work: Work,
    graph: Inferred,
    pub initial_groups: Inferred,
}

impl CreateWorkQueue_WorkQueue {
    pub fn new(work: Work) -> Self {
        Self { work, graph: WorkGraph::new(work), initial_groups: self.graph.mark_initial_groups_pending() }
    }

    pub async fn run(&self, on_events: Box<dyn Fn(Vec<WorkEvent>) -> ()>) -> Inferred { todo!("translate CallExpression at Kotlin line 46") }

    async fn receive_batch<T>(&self) -> Vec<T> { todo!("translate CallExpression at Kotlin line 120") }
}

pub struct CreateWorkQueue_WorkQueue_Companion {
    pub completion_channel_capacity: i32,
}

impl CreateWorkQueue_WorkQueue_Companion {
    pub fn new() -> Self {
        Self { completion_channel_capacity: 1_024 }
    }
}
