// Draft only. Source core/engine/runtime/src/main/kotlin/viaduct/engine/runtime/Value.kt
use std::collections::{HashMap, HashSet};
use vd_shared_deferred::deferred_extensions::CompletionCaller;
use vd_shared_deferred::deferred_extensions::cancelled_deferred;
use vd_shared_deferred::deferred_extensions::completed_deferred;
use vd_shared_deferred::thread_local_coroutine_context_manager::current_request_parent_job_or_null;
use vd_shared_deferred::deferred_extensions::exceptional_deferred;
use vd_shared_deferred::deferred_extensions::exceptionally_compose;
use vd_shared_deferred::deferred_extensions::maybe_rethrow_completion_handler_exception;
use vd_shared_deferred::deferred_extensions::propagate_local_failure;
use vd_shared_deferred::deferred_extensions::propagate_upstream_failure;
use vd_shared_deferred::deferred_extensions::then_apply;
use vd_shared_deferred::deferred_extensions::then_compose;
use vd_shared_deferred::deferred_extensions::wait_all_deferreds;

// Kotlin line 22
pub trait Value<T> {
    fn map<U>(&self, block: Box<dyn Fn(T) -> U>) -> Value<U>;
    fn flat_map<U>(&self, block: Box<dyn Fn(T) -> Value<U>>) -> Value<U>;
    fn as_deferred(&self) -> Deferred<T>;
    async fn await_(&self) -> T;
    async fn await_or_else(&self, block: Box<dyn Fn(KotlinError) -> Inferred>) -> T;
    fn get_completed(&self) -> T;
    fn recover(&self, block: Box<dyn Fn(KotlinError) -> Value<T>>) -> Value<T>;
    fn then_apply<U>(&self, block: Box<dyn Fn(Option<T>, Option<KotlinError>) -> U>) -> Value<U>;
    fn on_completion(&self, block: Box<dyn Fn(Option<T>, Option<KotlinError>) -> ()>);
    fn then_compose<U>(&self, block: Box<dyn Fn(Option<T>, Option<KotlinError>) -> Value<U>>) -> Value<U>;
}

pub trait Value_Sync<T> {
    fn get_or_throw(&self) -> T;
    async fn await_(&self) -> Inferred { get_or_throw() }
}

pub struct Value_SyncValue<T> {
    pub value: T,
}

impl<T> Value_SyncValue<T> {
    pub fn new(value: T) -> Self {
        Self { value }
    }

    pub fn get_or_throw(&self) -> T { self.value }

    pub fn get_completed(&self) -> T { self.value }

    pub fn map<U>(&self, block: Box<dyn Fn(T) -> U>) -> Value<U> { SyncValue::new(block(self.value)) }

    pub fn flat_map<U>(&self, block: Box<dyn Fn(T) -> Value<U>>) -> Value<U> { block(self.value) }

    pub fn as_deferred(&self) -> Deferred<T> { completed_deferred(self.value) }

    pub fn recover(&self, block: Box<dyn Fn(KotlinError) -> Value<T>>) -> Value<T> { self }

    pub async fn await_or_else(&self, block: Box<dyn Fn(KotlinError) -> Inferred>) -> T { self.value }

    pub fn then_apply<U>(&self, block: Box<dyn Fn(Option<T>, Option<KotlinError>) -> U>) -> Value<U> { SyncValue::new(block(self.value, None)) }

    pub fn on_completion(&self, block: Box<dyn Fn(Option<T>, Option<KotlinError>) -> ()>) -> Inferred { block(self.value, None) }

    pub fn then_compose<U>(&self, block: Box<dyn Fn(Option<T>, Option<KotlinError>) -> Value<U>>) -> Value<U> { block(self.value, None) }
}

pub struct Value_SyncThrow<T> {
    pub throwable: KotlinError,
}

impl<T> Value_SyncThrow<T> {
    pub fn new(throwable: KotlinError) -> Self {
        Self { throwable }
    }

    pub fn map<U>(&self, block: Box<dyn Fn(T) -> U>) -> Value<U> { todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 136") }

    pub fn flat_map<U>(&self, block: Box<dyn Fn(T) -> Value<U>>) -> Value<U> { todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 138") }

    pub fn get_completed(&self) -> T { get_or_throw() }

    pub fn as_deferred(&self) -> Deferred<T> { exceptional_deferred(self.throwable) }

    pub fn recover(&self, block: Box<dyn Fn(KotlinError) -> Value<T>>) -> Value<T> { block(self.throwable) }

    pub async fn await_or_else(&self, block: Box<dyn Fn(KotlinError) -> Inferred>) -> T { block(self.throwable) }

    pub fn then_apply<U>(&self, block: Box<dyn Fn(Option<T>, Option<KotlinError>) -> U>) -> Value<U> { SyncValue::new(block(None, self.throwable)) }

    pub fn on_completion(&self, block: Box<dyn Fn(Option<T>, Option<KotlinError>) -> ()>) -> Inferred { block(None, self.throwable) }

    pub fn then_compose<U>(&self, block: Box<dyn Fn(Option<T>, Option<KotlinError>) -> Value<U>>) -> Value<U> { block(None, self.throwable) }

    pub fn get_or_throw(&self) -> T { todo!("map exception to Result at Kotlin line 154") }
}

pub struct Value_AsyncDeferred<T> {
    pub deferred: Deferred<T>,
}

impl<T> Value_AsyncDeferred<T> {
    pub fn new(deferred: Deferred<T>) -> Self {
        Self { deferred }
    }

    pub fn map<U>(&self, block: Box<dyn Fn(T) -> U>) -> Value<U> { from_deferred(self.deferred.then_apply(block)) }

    pub fn flat_map<U>(&self, block: Box<dyn Fn(T) -> Value<U>>) -> Value<U> { from_deferred(self.deferred.todo!("translate CallExpression at Kotlin line 164")) }

    pub fn as_deferred(&self) -> Inferred { self.deferred }

    pub async fn await_(&self) -> Inferred { self.deferred.await_() }

    pub async fn await_or_else(&self, block: Box<dyn Fn(KotlinError) -> Inferred>) -> T { todo!("translate CallExpression at Kotlin line 178").await_() }

    pub fn get_completed(&self) -> T { self.deferred.get_completed() }

    pub fn recover(&self, block: Box<dyn Fn(KotlinError) -> Value<T>>) -> Value<T> { from_deferred(self.deferred.todo!("translate CallExpression at Kotlin line 185")) }

    pub fn then_apply<U>(&self, block: Box<dyn Fn(Option<T>, Option<KotlinError>) -> U>) -> Value<U> { from_deferred(self.deferred.handle(block)) }

    pub fn on_completion(&self, block: Box<dyn Fn(Option<T>, Option<KotlinError>) -> ()>) {
        let caller = CompletionCaller::capture();
        if self.deferred.is_completed {
            let cause = self.deferred.get_completion_exception_or_null();
            if caller.control_flow_cancellation(cause) != None { return };
            self.deferred.invoke_completion_callback(cause, block);
            return;
        };
        let request_job = todo!("translate SafeQualifiedExpression at Kotlin line 207");
        self.deferred.todo!("translate CallExpression at Kotlin line 209");
    }

    pub fn then_compose<U>(&self, block: Box<dyn Fn(Option<T>, Option<KotlinError>) -> Value<U>>) -> Value<U> {
        if self.deferred.is_completed {
            return from_deferred(self.deferred.handle(block).todo!("translate CallExpression at Kotlin line 219"));
        };
        return then_compose_pending(block);
    }

    fn then_compose_pending<U>(&self, block: Box<dyn Fn(Option<T>, Option<KotlinError>) -> Value<U>>) -> Value<U> {
        let caller = CompletionCaller::capture();
        let request_parent = todo!("translate SafeQualifiedExpression at Kotlin line 234");
        let result = CompletableDeferred::new(request_parent);
        let inner_ref = AtomicReference::new(None);
        result.todo!("translate CallExpression at Kotlin line 238");
        self.deferred.todo!("translate CallExpression at Kotlin line 246");
        return from_deferred(result);
    }
}

pub struct Value_Companion {
    pub null_value: Inferred,
}

impl Value_Companion {
    pub fn new() -> Self {
        Self { null_value: Value::from_value(None) }
    }

    pub fn from_value<T>(&self, value: T) -> Sync<T> { SyncValue::new(value) }

    pub fn from_throwable<T>(&self, throwable: KotlinError) -> Sync<T> { SyncThrow::new(throwable) }

    pub fn wait_all<T>(&self, values: Vec<Value<T>>) -> Value<()> {
        if values.is_empty() { return from_value(Unit) };
        let deferreds = vec![];
        values.todo!("translate CallExpression at Kotlin line 309");
        return if deferreds.is_empty() {
            from_value(Unit);
        } else {
            from_deferred(wait_all_deferreds(deferreds));
        };
    }

    pub fn from_deferred<T>(&self, deferred: Deferred<T>) -> Value<T> { if deferred.is_completed {
        todo!("translate TryExpression at Kotlin line 338");
    } else {
        AsyncDeferred::new(deferred);
    } }

    pub fn from_result<T>(&self, result: Result<T>) -> Value<T> { if result.is_success {
        from_value(result.get_or_throw());
    } else {
        from_throwable(todo!("translate PostfixExpression at Kotlin line 356"));
    } }
}

// Kotlin line 363
fn invoke_completion_callback<T>(receiver: Deferred<T>, cause: Option<KotlinError>, block: Box<dyn Fn(Option<T>, Option<KotlinError>) -> ()>) {
    todo!("translate TryExpression at Kotlin line 369");
}
