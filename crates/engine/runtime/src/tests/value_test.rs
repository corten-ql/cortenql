// Ported from ValueTest.kt, with tests of the same method combined. ValueThenComposeTest.kt mostly tests what
// the `vd_shared_deferred` crate does here, and has its tests there.
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use vd_shared_deferred::deferred::{CompletableDeferred, Outcome};
use vd_shared_deferred::deferred_extensions::completed_deferred;
use vd_shared_deferred::job::{cancellation, Job};
use vd_shared_deferred::thread_local_coroutine_context_manager::with_request_parent_job;
use vd_shared_errors::throwable::{IllegalStateException, Throwable};

use super::{failure, TestException};
use crate::value::Value::{self, Async, Failed, Sync};

fn test_failure() -> Throwable {
    TestException.into()
}
fn pending() -> (CompletableDeferred<i32>, Value<i32>) {
    let deferred = CompletableDeferred::new(None);
    let value = Value::from_deferred(deferred.clone());
    assert!(matches!(value, Async(_)));
    (deferred, value)
}

#[test]
fn sync_values() {
    assert_eq!(1, Sync(1).get_completed().unwrap());
    assert_eq!(Sync(6), Sync(2).map(|v| Ok(v * 3)).unwrap());
    assert_eq!(Sync(6), Sync(2).flat_map(|v| Ok(Sync(v * 3))).unwrap());
    assert_eq!(Sync(2), Sync(2).recover(|_| panic!("not failed")).unwrap());
    assert_eq!(Sync(6), Sync(2).then_apply(|v| Ok(v? * 3)).unwrap());
    assert_eq!(Sync(6), Sync(2).then_compose(|v| Ok(Sync(v? * 3))).unwrap());
    assert_eq!(2, Sync(2).as_deferred().get_completed().unwrap().unwrap());
}

/// The failure of a callback goes to the caller, not into the value.
#[test]
fn sync_callback_failures() {
    failure::<TestException>(Sync(2).map(|_| Err::<i32, _>(test_failure())));
    failure::<TestException>(Sync(2).flat_map(|_| Err::<Value<i32>, _>(test_failure())));
    failure::<TestException>(Sync(2).then_apply(|_| Err::<i32, _>(test_failure())));
    failure::<TestException>(Sync(2).then_compose(|_| Err::<Value<i32>, _>(test_failure())));
    let failed = || Failed::<i32>(Throwable::message("original"));
    failure::<TestException>(failed().recover(|_| Err(test_failure())));
    failure::<TestException>(failed().then_apply(|_| Err::<i32, _>(test_failure())));
    failure::<TestException>(failed().then_compose(|_| Err::<Value<i32>, _>(test_failure())));
}

#[test]
fn failed_values() {
    let failed = Failed::<i32>(test_failure());
    failure::<TestException>(failed.get_completed());
    failure::<TestException>(failed.as_deferred().get_completed().unwrap());
    assert_eq!(failed, failed.clone().map(|_| -> Outcome<i32> { panic!("failed") }).unwrap());
    assert_eq!(failed, failed.clone().flat_map(|_| -> Outcome<Value<i32>> { panic!("failed") }).unwrap());
    assert_eq!(Sync(2), failed.clone().recover(|_| Ok(Sync(2))).unwrap());
    let check = |outcome: Outcome<i32>| assert!(outcome.unwrap_err().is::<TestException>());
    let applied = failed.clone().then_apply(move |outcome| {
        check(outcome);
        Ok(3)
    });
    assert_eq!(Sync(3), applied.unwrap());
    let composed = failed.then_compose(move |outcome| {
        check(outcome);
        Ok(Sync(3))
    });
    assert_eq!(Sync(3), composed.unwrap());
}

#[test]
fn from_deferred() {
    assert_eq!(Sync(1), Value::from_deferred(completed_deferred(1)));
    let (deferred, value) = pending();
    assert!(value.as_deferred().same(&deferred));
    failure::<IllegalStateException>(value.get_completed());

    let cancelled = CompletableDeferred::<i32>::new(None);
    cancelled.cancel(cancellation("stop"));
    let value = Value::from_deferred(cancelled);
    assert!(value.as_deferred().is_cancelled());
    assert_eq!("stop", (*value.get_completed().unwrap_err()).to_string());
}

#[test]
fn pending_values() {
    let (deferred, value) = pending();
    let mapped = value.clone().map(|v| Ok(v * 3)).unwrap();
    let flat_mapped = value.clone().flat_map(|v| Ok(Sync(v * 3))).unwrap();
    let applied = value.clone().then_apply(|v| Ok(v? * 3)).unwrap();
    let composed = value.clone().then_compose(|v| Ok(Sync(v? * 3))).unwrap();
    for pending in [&mapped, &flat_mapped, &applied, &composed] {
        assert!(matches!(pending, Async(_)));
    }
    let failing: [Value<i32>; 5] = [
        value.clone().map(|_| Err(test_failure())).unwrap(),
        value.clone().flat_map(|_| Err(test_failure())).unwrap(),
        value.clone().then_apply(|_| Err(test_failure())).unwrap(),
        value.clone().then_compose(|_| Err(test_failure())).unwrap(),
        value.clone().then_compose(|_| Ok(Failed(test_failure()))).unwrap(),
    ];
    let not_recovered = value.recover(|_| Err(test_failure())).unwrap();
    deferred.complete(2);
    for value in [mapped, flat_mapped, applied, composed] {
        assert_eq!(6, value.get_completed().unwrap());
    }
    for value in failing {
        failure::<TestException>(value.get_completed());
    }
    assert_eq!(2, not_recovered.get_completed().unwrap());
}

#[test]
fn pending_failures() {
    let (deferred, value) = pending();
    let check = |failure: &Throwable| assert!(failure.is::<TestException>());
    let recovered = value.clone().recover(move |e| {
        check(&e);
        Ok(Sync(3))
    });
    let applied = value.clone().then_apply(move |outcome| {
        check(&outcome.unwrap_err());
        Ok(3)
    });
    let composed = value.then_compose(move |outcome| {
        check(&outcome.unwrap_err());
        Ok(Sync(3))
    });
    deferred.complete_exceptionally(test_failure());
    for value in [recovered, applied, composed] {
        assert_eq!(3, value.unwrap().get_completed().unwrap());
    }
}

/// A transformation after the deferred completed gives a synchronous value.
#[test]
fn completed_after_creation() {
    let (deferred, value) = pending();
    deferred.complete(2);
    assert_eq!(Sync(6), value.clone().map(|v| Ok(v * 3)).unwrap());
    assert_eq!(Sync(6), value.clone().flat_map(|v| Ok(Sync(v * 3))).unwrap());
    assert_eq!(Sync(6), value.clone().then_apply(|v| Ok(v? * 3)).unwrap());
    assert_eq!(Sync(6), value.clone().then_compose(|v| Ok(Sync(v? * 3))).unwrap());
    failure::<TestException>(value.map(|_| Err::<i32, _>(test_failure())).unwrap().get_completed());

    let (deferred, value) = pending();
    deferred.complete_exceptionally(test_failure());
    assert_eq!(Sync(3), value.clone().recover(|_| Ok(Sync(3))).unwrap());
    assert_eq!(Sync(3), value.clone().then_apply(|_| Ok(3)).unwrap());
    assert_eq!(Sync(3), value.then_compose(|_| Ok(Sync(3))).unwrap());
}

#[tokio::test]
async fn await_or_else() {
    assert_eq!(42, Sync(42).await_or_else(|_| panic!("not failed")).await.unwrap());
    let original = test_failure();
    let expected = original.clone();
    let fallback = move |failure: Throwable| {
        assert!(failure.same(&expected));
        Ok(-1)
    };
    assert_eq!(-1, Failed(original.clone()).await_or_else(fallback.clone()).await.unwrap());
    let (deferred, value) = pending();
    deferred.complete_exceptionally(original);
    assert_eq!(-1, value.await_or_else(fallback).await.unwrap());
    let (deferred, value) = pending();
    deferred.complete(42);
    assert_eq!(42, value.await_or_else(|_| panic!("not failed")).await.unwrap());
    let failed = Failed::<i32>(Throwable::message("original"));
    failure::<TestException>(failed.await_or_else(|_| Err(test_failure())).await);
}

#[test]
fn from_outcome() {
    assert_eq!(Sync(1), Value::from_outcome(Ok(1)));
    let error = test_failure();
    assert_eq!(Failed::<i32>(error.clone()), Value::from_outcome(Err(error)));
}

#[test]
fn wait_all() {
    assert_eq!(Sync(()), Value::<i32>::wait_all(&[]));
    assert_eq!(Sync(()), Value::wait_all(&[Sync(1), Sync(2)]));
    let error = test_failure();
    let (_never_completed, value) = pending();
    assert_eq!(Failed(error.clone()), Value::wait_all(&[Sync(1), value, Failed(error), Sync(2)]));

    let (first, a) = pending();
    let (second, b) = pending();
    let all = Value::wait_all(&[a, b]);
    assert!(all.get_completed().is_err());
    first.complete(1);
    assert!(all.get_completed().is_err());
    second.complete(2);
    all.get_completed().unwrap();
}

/// Cancelling the result also cancels what the callback returned.
#[test]
fn then_compose_cancels_the_inner_value() {
    let (source, value) = pending();
    let inner = CompletableDeferred::<i32>::new(None);
    let returned = Value::from_deferred(inner.clone());
    let composed = value.then_compose(move |_| Ok(returned)).unwrap().as_deferred();
    source.complete(1);
    assert!(!composed.is_completed());
    composed.cancel(cancellation("stop"));
    assert!(inner.is_cancelled());
}

#[test]
fn on_completion() {
    let seen = Arc::new(Mutex::new(Vec::new()));
    let record = || {
        let seen = seen.clone();
        move |outcome: Outcome<i32>| seen.lock().unwrap().push(outcome.ok())
    };
    Sync(1).on_completion(record());
    Failed(test_failure()).on_completion(record());
    let (deferred, value) = pending();
    value.clone().on_completion(record());
    assert_eq!(2, seen.lock().unwrap().len());
    deferred.complete(3);
    value.on_completion(record());
    assert_eq!(vec![Some(1), None, Some(3), Some(3)], *seen.lock().unwrap());
}

#[tokio::test]
async fn callbacks_do_not_run_after_the_request_is_cancelled() {
    let calls = Arc::new(AtomicUsize::new(0));
    let job = Job::supervisor(None);
    let (deferred, value) = pending();
    let (observed, composed) = (calls.clone(), calls.clone());
    let result = with_request_parent_job(job.clone(), async move {
        value.clone().on_completion(move |_| {
            observed.fetch_add(1, Ordering::SeqCst);
        });
        value.then_compose(move |_| {
            composed.fetch_add(1, Ordering::SeqCst);
            Ok(Sync(1))
        })
    });
    let result = result.await.unwrap().as_deferred();
    job.cancel(cancellation("request ended"));
    deferred.complete(1);
    assert_eq!(0, calls.load(Ordering::SeqCst));
    assert!(result.is_cancelled());
}
