// Draft only. Source core/engine/runtime/src/jmh/kotlin/viaduct/engine/runtime/execution/ValueBenchmark.kt
use std::collections::{HashMap, HashSet};
use vd_shared_deferred::thread_local_coroutine_context_manager::RequestParentJobContextElement;
use vd_shared_deferred::deferred_extensions::completed_deferred;
use vd_shared_deferred::deferred_extensions::then_apply;
use crate::value::Value;

// Kotlin line 28
pub struct ValueBenchmark {
    type_: Type,
    pending_deferred: Deferred<i32>,
    completed_deferred: Deferred<i32>,
    pending_value: Value<i32>,
    completed_value: Value<i32>,
}

impl ValueBenchmark {
    pub fn new() -> Self {
        Self { type_: todo!("derive property at Kotlin line 37"), pending_deferred: todo!("derive property at Kotlin line 40"), completed_deferred: todo!("derive property at Kotlin line 41"), pending_value: todo!("derive property at Kotlin line 42"), completed_value: todo!("derive property at Kotlin line 43") }
    }

    pub fn init_state(&self) {
        self.pending_deferred = CompletableDeferred::new();
        self.completed_deferred = completed_deferred(1);
        self.pending_value = Value::from_deferred(CompletableDeferred::new());
        self.completed_value = Value::from_deferred(completed_deferred(1));
    }

    pub fn map_pending_deferred(&self, blackhole: Blackhole) {
        if self.type_ == Type::deferred {
            let result = self.pending_deferred.todo!("translate CallExpression at Kotlin line 59");
            blackhole.consume(result);
        };
    }

    pub fn map_pending_value(&self, blackhole: Blackhole) {
        if self.type_ == Type::value {
            let result = self.pending_value.todo!("translate CallExpression at Kotlin line 67");
            blackhole.consume(result);
        };
    }

    pub fn map_complete_deferred(&self, blackhole: Blackhole) {
        if self.type_ == Type::deferred {
            let result = self.completed_deferred.todo!("translate CallExpression at Kotlin line 75");
            blackhole.consume(result);
        };
    }

    pub fn map_complete_value(&self, blackhole: Blackhole) {
        if self.type_ == Type::value {
            let result = self.completed_value.todo!("translate CallExpression at Kotlin line 83");
            blackhole.consume(result);
        };
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ValueBenchmark_Type {
    Value,
    Deferred
}

// Kotlin line 89
pub struct ValueCompletionBenchmark {
    pub input: Input,
    pub observer: Observer,
    sum: i64,
    callback: Box<dyn Fn(Option<i32>, Option<KotlinError>) -> ()>,
}

impl ValueCompletionBenchmark {
    pub fn new() -> Self {
        Self { input: todo!("derive property at Kotlin line 100"), observer: todo!("derive property at Kotlin line 103"), sum: 0i64, callback: todo!("translate LambdaExpression at Kotlin line 107") }
    }

    pub fn observe(&self, request: SharedRequest, blackhole: Blackhole) {
        let previous = request.context_element.update_thread_context(EmptyCoroutineContext);
        todo!("translate TryExpression at Kotlin line 136");
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ValueCompletionBenchmark_Input {
    SYNC,
    PENDING,
    COMPLETED_AFTER_WRAPPING
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ValueCompletionBenchmark_Observer {
    THEN_APPLY,
    ON_COMPLETION
}

pub struct ValueCompletionBenchmark_SharedRequest {
    pub parent: CompletableJob,
    pub context_element: RequestParentJobContextElement,
}

impl ValueCompletionBenchmark_SharedRequest {
    pub fn new() -> Self {
        Self { parent: todo!("derive property at Kotlin line 114"), context_element: todo!("derive property at Kotlin line 115") }
    }

    pub fn setup(&self) {
        self.parent = SupervisorJob::new();
        self.context_element = RequestParentJobContextElement::new(self.parent);
    }

    pub fn cleanup(&self) {
        assert!(self.parent.children.none());
        self.parent.cancel();
    }
}
