// Draft only. Source core/engine/runtime/src/jmh/kotlin/viaduct/engine/runtime/execution/ValueComposeBenchmark.kt
use std::collections::{HashMap, HashSet};
use vd_shared_deferred::thread_local_coroutine_context_manager::RequestParentJobContextElement;
use crate::value::Value;

// Kotlin line 23
pub struct ValueComposeBenchmark {
    pub outcome: String,
    parent: Job,
    context: RequestParentJobContextElement,
}

impl ValueComposeBenchmark {
    pub fn new() -> Self {
        Self { outcome: todo!("derive property at Kotlin line 30"), parent: todo!("derive property at Kotlin line 33"), context: todo!("derive property at Kotlin line 34") }
    }

    pub fn setup(&self) {
        self.parent = SupervisorJob::new();
        self.context = RequestParentJobContextElement::new(self.parent);
    }

    pub fn cleanup(&self) {
        todo!("translate TryExpression at Kotlin line 44");
    }

    pub fn compose(&self) -> i32 {
        let previous = self.context.update_thread_context(EmptyCoroutineContext);
        return todo!("translate TryExpression at Kotlin line 54");
    }
}
