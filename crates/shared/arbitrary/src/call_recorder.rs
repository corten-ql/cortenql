// Draft only. Source core/shared/arbitrary/src/main/kotlin/viaduct/arbitrary/graphql/CallRecorder.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 12
pub struct CallRecorder<T, R> {
    log: Inferred,
    pub log: Vec<Entry<T, R>>,
    pub arg: T,
    pub result: Result<R>,
    pub time: Duration,
}

impl<T, R> CallRecorder<T, R> {
    pub fn new() -> Self {
        Self { log: CopyOnWriteArrayList::new(), log: todo!("derive property at Kotlin line 25"), arg: todo!("derive property at Kotlin line 28"), result: todo!("derive property at Kotlin line 34"), time: todo!("derive property at Kotlin line 40") }
    }

    pub fn single_entry(&self) -> Entry<T, R> {
        todo!("translate CallExpression at Kotlin line 53");
        return self.log[0];
    }

    pub fn record(&self, arg: T, timed_value: TimedValue<Result<R>>) -> R {
        self.log += Entry::new(arg, timed_value.value, timed_value.duration);
        return timed_value.value.get_or_throw();
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct CallRecorder_Entry<T, R> {
    pub arg: T,
    pub result: Result<R>,
    pub time: Duration,
}

impl<T, R> CallRecorder_Entry<T, R> {
    pub fn new(arg: T, result: Result<R>, time: Duration) -> Self {
        Self { arg, result, time }
    }

    pub fn to_string(&self) -> String { format!("arg={} result={} time={}", self.arg, self.result, self.time) }
}

pub struct CallRecorder_Companion {

}

impl CallRecorder_Companion {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn invoke<T, R>(&self, fn_: Box<dyn Fn(T) -> R>) -> AsyncCallRecorder<T, R> { AsyncCallRecorder::new(fn_) }

    pub fn sync<T, R>(&self, fn_: Box<dyn Fn(T) -> R>) -> SyncCallRecorder<T, R> { SyncCallRecorder::new(fn_) }
}

// Kotlin line 79
pub struct AsyncCallRecorder<T, R> {
    fn_: Box<dyn Fn(T) -> R>,
}

impl<T, R> AsyncCallRecorder<T, R> {
    pub fn new(fn_: Box<dyn Fn(T) -> R>) -> Self {
        Self { fn_ }
    }

    pub async fn invoke(&self, arg: T) -> R {
        let timed_value = todo!("translate CallExpression at Kotlin line 85");
        return record(arg, timed_value);
    }
}

// Kotlin line 94
pub struct SyncCallRecorder<T, R> {
    fn_: Box<dyn Fn(T) -> R>,
}

impl<T, R> SyncCallRecorder<T, R> {
    pub fn new(fn_: Box<dyn Fn(T) -> R>) -> Self {
        Self { fn_ }
    }

    pub fn invoke(&self, arg: T) -> R {
        let timed_value = todo!("translate CallExpression at Kotlin line 100");
        return record(arg, timed_value);
    }
}
