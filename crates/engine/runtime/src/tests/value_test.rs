// Draft only. Source core/engine/runtime/src/test/kotlin/viaduct/engine/runtime/ValueTest.kt
use std::collections::{HashMap, HashSet};
use vd_shared_deferred::deferred_extensions::completable_deferred;
use vd_shared_deferred::deferred_extensions::completed_deferred;

// Kotlin line 19
pub struct ValueTest {

}

impl ValueTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn from_value_get_or_throw(&self) {
        assert_eq!(1, Value::from_value(1)::get_or_throw());
    }

    pub fn from_value_map(&self) {
        assert_eq!(Value::from_value(6), Value::from_value(2)::todo!("translate CallExpression at Kotlin line 31"));
    }

    pub fn from_value_map_throws(&self) {
        todo!("translate CallExpression at Kotlin line 37");
    }

    pub fn from_value_flat_map(&self) {
        assert_eq!(Value::from_value(6), Value::from_value(2)::todo!("translate CallExpression at Kotlin line 47"));
    }

    pub fn from_value_flat_map_throws(&self) {
        todo!("translate CallExpression at Kotlin line 53");
    }

    pub fn from_value_as_deferred(&self) { todo!("translate CallExpression at Kotlin line 60") }

    pub fn from_value_recover(&self) {
        assert_eq!(Value::from_value(2), Value::from_value(2)::todo!("translate CallExpression at Kotlin line 69"));
    }

    pub fn from_value_recover_throws(&self) {
        assert_eq!(Value::from_value(2), Value::from_value(2)::todo!("translate CallExpression at Kotlin line 78"));
    }

    pub fn from_value_then_apply(&self) {
        assert_eq!(Value::from_value(6), Value::from_value(2)::todo!("translate CallExpression at Kotlin line 86"));
    }

    pub fn from_value_then_apply_throws(&self) {
        todo!("translate CallExpression at Kotlin line 96");
    }

    pub fn from_value_then_compose(&self) {
        assert_eq!(Value::from_value(6), Value::from_value(2)::todo!("translate CallExpression at Kotlin line 105"));
    }

    pub fn from_value_then_compose_throws(&self) {
        todo!("translate CallExpression at Kotlin line 115");
    }

    pub fn from_throwable_get_or_throw(&self) {
        todo!("translate CallExpression at Kotlin line 122");
    }

    pub fn from_throwable_map(&self) {
        let v = Value::from_throwable(RuntimeException::new());
        let v2 = v.todo!("translate CallExpression at Kotlin line 130");
        assert_eq!(v, v2);
    }

    pub fn from_throwable_map_throws(&self) {
        let v = Value::from_throwable(RuntimeException::new());
        assert_eq!(v, v.todo!("translate CallExpression at Kotlin line 139"));
    }

    pub fn from_throwable_flat_map(&self) {
        let v = Value::from_throwable(RuntimeException::new());
        let v2 = v.todo!("translate CallExpression at Kotlin line 145");
        assert_eq!(v, v2);
    }

    pub fn from_throwable_flat_map_throws(&self) {
        let v = Value::from_throwable(RuntimeException::new());
        assert_eq!(v, v.todo!("translate CallExpression at Kotlin line 154"));
    }

    pub fn from_throwable_as_deferred(&self) { todo!("translate CallExpression at Kotlin line 159") }

    pub fn from_throwable_recover(&self) {
        assert_eq!(Value::from_value(2), Value::from_throwable(RuntimeException::new())::todo!("translate CallExpression at Kotlin line 172"));
    }

    pub fn from_throwable_recover_throws(&self) {
        todo!("translate CallExpression at Kotlin line 178");
    }

    pub fn from_throwable_then_apply(&self) {
        let v = Value::from_throwable(RuntimeException::new())::todo!("translate CallExpression at Kotlin line 186");
        assert_eq!(Value::from_value(3), v);
    }

    pub fn from_throwable_then_apply_throws(&self) {
        todo!("translate CallExpression at Kotlin line 196");
    }

    pub fn from_throwable_then_compose(&self) {
        let v = Value::from_throwable(RuntimeException::new())::todo!("translate CallExpression at Kotlin line 205");
        assert_eq!(Value::from_value(3), v);
    }

    pub fn from_throwable_then_compose_throws(&self) {
        todo!("translate CallExpression at Kotlin line 215");
    }

    pub fn from_deferred_completed_deferred(&self) {
        assert_eq!(Value::from_value(1), Value::from_deferred(completed_deferred(1)));
    }

    pub fn from_deferred_cancelled_completed_deferred_stays_cancelled(&self) {
        let cancel = CancellationException::new("stop".to_owned());
        let def = CompletableDeferred::new()::todo!("translate CallExpression at Kotlin line 232");
        let value = Value::from_deferred(def);
        let deferred = value.as_deferred();
        assert!(deferred.is_cancelled);
        let thrown = todo!("translate CallExpression at Kotlin line 238");
        assert_eq!("stop".to_owned(), thrown.message);
    }

    pub fn from_deferred_pending_deferred(&self) {
        let def = CompletableDeferred::new();
        let v = Value::from_deferred(def);
        assert!(todo!("translate IsExpression at Kotlin line 246"));
        assert_same(def, v.as_deferred());
    }

    pub fn from_deferred_map_pending_deferred(&self) { todo!("translate CallExpression at Kotlin line 252") }

    pub fn from_deferred_map_pending_deferred_throws(&self) { todo!("translate CallExpression at Kotlin line 262") }

    pub fn from_deferred_map_completed_deferred(&self) {
        let def = CompletableDeferred::new();
        let v = Value::from_deferred(def)::todo!("translate CallExpression at Kotlin line 275");
        assert_eq!(Value::from_value(6), v);
    }

    pub fn from_deferred_map_completed_deferred_throws(&self) { todo!("translate CallExpression at Kotlin line 285") }

    pub fn from_deferred_flat_map_pending_deferred(&self) { todo!("translate CallExpression at Kotlin line 298") }

    pub fn from_deferred_flat_map_pending_deferred_throws(&self) { todo!("translate CallExpression at Kotlin line 308") }

    pub fn from_deferred_flat_map_completed_deferred(&self) { todo!("translate CallExpression at Kotlin line 320") }

    pub fn from_deferred_as_deferred(&self) {
        let def = CompletableDeferred::new();
        assert_same(def, Value::from_deferred(def)::as_deferred());
    }

    pub fn from_deferred_recover_pending_deferred(&self) {
        todo!("translate CallExpression at Kotlin line 341");
    }

    pub fn from_deferred_recover_pending_deferred_throws(&self) { todo!("translate CallExpression at Kotlin line 355") }

    pub fn from_deferred_recover_completed_deferred(&self) {
        todo!("translate CallExpression at Kotlin line 365");
    }

    pub fn from_deferred_then_apply_pending_deferred(&self) {
        todo!("translate CallExpression at Kotlin line 381");
    }

    pub fn from_deferred_then_apply_exceptional_pending_deferred(&self) {
        todo!("translate CallExpression at Kotlin line 397");
    }

    pub fn from_deferred_then_apply_completed_deferred(&self) {
        let def = CompletableDeferred::new();
        let value = Value::from_deferred(def)::todo!("translate CallExpression at Kotlin line 414");
        assert_eq!(Value::from_value(6), value);
    }

    pub fn from_deferred_then_apply_exceptional_completed_deferred(&self) {
        let def = CompletableDeferred::new();
        let value = Value::from_deferred(def)::todo!("translate CallExpression at Kotlin line 432");
        assert_eq!(Value::from_value(3), value);
    }

    pub fn from_deferred_then_compose_pending_deferred(&self) {
        todo!("translate CallExpression at Kotlin line 449");
    }

    pub fn from_deferred_then_compose_exceptional_pending_deferred(&self) {
        todo!("translate CallExpression at Kotlin line 464");
    }

    pub fn from_deferred_then_compose_completed_deferred(&self) {
        let def = CompletableDeferred::new();
        let value = Value::from_deferred(def)::todo!("translate CallExpression at Kotlin line 480");
        assert_eq!(Value::from_value(6), value);
    }

    pub fn from_deferred_then_compose_exceptional_completed_deferred(&self) {
        let def = CompletableDeferred::new();
        let value = Value::from_deferred(def)::todo!("translate CallExpression at Kotlin line 498");
        assert_eq!(Value::from_value(3), value);
    }

    pub fn from_value_await_or_else(&self) { todo!("translate CallExpression at Kotlin line 515") }

    pub fn from_throwable_await_or_else(&self) { todo!("translate CallExpression at Kotlin line 527") }

    pub fn from_deferred_await_or_else_pending_completing_successfully(&self) { todo!("translate CallExpression at Kotlin line 541") }

    pub fn from_deferred_await_or_else_pending_completing_exceptionally(&self) { todo!("translate CallExpression at Kotlin line 556") }

    pub fn from_throwable_await_or_else_block_throws(&self) { todo!("translate CallExpression at Kotlin line 573") }

    pub fn from_result_successful_result(&self) {
        assert_eq!(Value::from_value(1), Value::from_result(todo!("translate CallExpression at Kotlin line 583")));
    }

    pub fn from_result_failed_result(&self) {
        let err = TestException::new();
        assert_eq!(Value::from_throwable(err), Value::from_result(todo!("translate CallExpression at Kotlin line 592")));
    }

    pub fn wait_all_empty(&self) {
        assert_eq!(Value::from_value(Unit), Value::wait_all(vec![]));
    }

    pub fn wait_all_sync_values(&self) {
        let values = vec![Value::from_value(1), Value::from_value(2)];
        assert_eq!(Value::from_value(Unit), Value::wait_all(values));
    }

    pub fn wait_all_throwable_values(&self) {
        let err = RuntimeException::new();
        let values = vec![Value::from_value(1), Value::from_throwable(err), Value::from_value(2)];
        assert_eq!(Value::from_throwable(err), Value::wait_all(values));
    }

    pub fn wait_all_async_values(&self) {
        let def1 = completable_deferred();
        let def2 = completable_deferred();
        let result = Value::wait_all(vec![Value::from_deferred(def1), Value::from_deferred(def2)]);
        todo!("translate CallExpression at Kotlin line 642");
        def1.complete(1);
        todo!("translate CallExpression at Kotlin line 646");
        def2.complete(2);
        assert_same(Unit, result.get_completed());
    }
}

pub struct ValueTest_TestException {

}

impl ValueTest_TestException {
    pub fn new() -> Self {
        Self {  }
    }
}

// Kotlin line 654
fn assert_not_null<T>(t: Option<T>, msg: Option<String>) -> T { t.unwrap_or_else(|| fail(msg)) }
