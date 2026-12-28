// Ported from ValueTest.kt, with tests of the same method combined.
use cortenql_errors::exceptions::InternalError;
use cortenql_errors::throwable::Throwable;
use futures_util::future::FutureExt;
use tokio::sync::oneshot;

use super::{failure, TestException};
use crate::runtime::value::Value::{self, Failed, Pending, Ready};
use crate::runtime::value::{cancellation, Outcome};

fn test_failure() -> Throwable {
    TestException.into()
}
/// A pending value, and what completes it.
fn pending() -> (oneshot::Sender<Outcome<i32>>, Value<i32>) {
    let (sender, receiver) = oneshot::channel();
    let value = Value::pending(async { receiver.await.expect("completed") });
    assert!(matches!(value, Pending(_)));
    (sender, value)
}

#[test]
fn ready_values() {
    assert_eq!(1, Ready(1).get_completed().unwrap());
    assert_eq!(Ready(6), Ready(2).map(|v| Ok(v * 3)).unwrap());
    assert_eq!(Ready(6), Ready(2).and_then(|v| Ok(Ready(v * 3))).unwrap());
    assert_eq!(Ready(2), Ready(2).or_else(|_| panic!("not failed")).unwrap());
    assert_eq!(Ready(6), Ready(2).then(|v| Ok(Ready(v? * 3))).unwrap());
    assert_eq!(Some(2), Ready(2).wait().now_or_never().map(Result::unwrap));
    assert_eq!(Ready(1), Value::from_outcome(Ok(1)));
}

/// The failure of a callback goes to the caller, not into the value.
#[test]
fn callback_failures_of_ready_values() {
    failure::<TestException>(Ready(2).map(|_| Err::<i32, _>(test_failure())));
    failure::<TestException>(Ready(2).and_then(|_| Err::<Value<i32>, _>(test_failure())));
    failure::<TestException>(Ready(2).then(|_| Err::<Value<i32>, _>(test_failure())));
    let failed = || Failed::<i32>(Throwable::message("original"));
    failure::<TestException>(failed().or_else(|_| Err(test_failure())));
    failure::<TestException>(failed().then(|_| Err::<Value<i32>, _>(test_failure())));
}

#[test]
fn failed_values() {
    let error = test_failure();
    let failed = Failed::<i32>(error.clone());
    assert_eq!(failed, Value::from_outcome(Err(error)));
    failure::<TestException>(failed.get_completed());
    assert_eq!(failed, failed.clone().map(|_| -> Outcome<i32> { panic!("failed") }).unwrap());
    assert_eq!(failed, failed.clone().and_then(|_| -> Outcome<Value<i32>> { panic!("failed") }).unwrap());
    assert_eq!(Ready(2), failed.clone().or_else(|_| Ok(Ready(2))).unwrap());
    let continued = failed.then(|outcome| {
        assert!(outcome.unwrap_err().is::<TestException>());
        Ok(Ready(3))
    });
    assert_eq!(Ready(3), continued.unwrap());
}

#[tokio::test]
async fn pending_values() {
    let (complete, value) = pending();
    failure::<InternalError>(value.get_completed());
    let derived = [
        value.clone().map(|v| Ok(v * 3)).unwrap(),
        value.clone().and_then(|v| Ok(Ready(v * 3))).unwrap(),
        value.clone().then(|v| Ok(Ready(v? * 3))).unwrap(),
    ];
    let failing: [Value<i32>; 4] = [
        value.clone().map(|_| Err(test_failure())).unwrap(),
        value.clone().and_then(|_| Err(test_failure())).unwrap(),
        value.clone().then(|_| Err(test_failure())).unwrap(),
        value.clone().then(|_| Ok(Failed(test_failure()))).unwrap(),
    ];
    let not_failed = value.clone().or_else(|_| Err(test_failure())).unwrap();
    complete.send(Ok(2)).unwrap();
    for value in derived {
        assert!(matches!(value, Pending(_)));
        assert_eq!(6, value.wait().await.unwrap());
    }
    for value in failing {
        failure::<TestException>(value.wait().await);
    }
    assert_eq!(2, not_failed.wait().await.unwrap());
    // What is derived from a value that is done is ready at once.
    assert_eq!(2, value.get_completed().unwrap());
    assert_eq!(Ready(6), value.map(|v| Ok(v * 3)).unwrap());
}

#[tokio::test]
async fn pending_failures() {
    let (complete, value) = pending();
    let recovered = value.clone().or_else(|failure| {
        assert!(failure.is::<TestException>());
        Ok(Ready(3))
    });
    let continued = value.clone().then(|outcome| {
        assert!(outcome.unwrap_err().is::<TestException>());
        Ok(Ready(3))
    });
    let skipped = value.and_then(|_| -> Outcome<Value<i32>> { panic!("failed") }).unwrap();
    assert!(complete.send(Err(test_failure())).is_ok());
    for value in [recovered, continued] {
        assert_eq!(3, value.unwrap().wait().await.unwrap());
    }
    failure::<TestException>(skipped.wait().await);
}

/// There is nothing to go on for.
#[tokio::test]
async fn a_cancellation_is_not_replaced() {
    let (complete, value) = pending();
    assert!(complete.send(Err(cancellation("stop"))).is_ok());
    for value in [value, Failed(cancellation("stop"))] {
        let value = value.or_else(|_| panic!("cancelled")).unwrap();
        assert_eq!("stop", (*value.wait().await.unwrap_err()).to_string());
    }
}

#[tokio::test]
async fn wait_all() {
    assert_eq!(Ready(()), Value::<i32>::wait_all(&[]));
    assert_eq!(Ready(()), Value::wait_all(&[Ready(1), Ready(2)]));
    let error = test_failure();
    let (_never_completed, value) = pending();
    assert_eq!(Failed(error.clone()), Value::wait_all(&[Ready(1), value, Failed(error), Ready(2)]));

    let ((first, a), (second, b)) = (pending(), pending());
    let all = Value::wait_all(&[a, b]);
    assert!(first.send(Err(test_failure())).is_ok());
    assert!(all.clone().wait().now_or_never().is_none());
    second.send(Ok(2)).unwrap();
    failure::<TestException>(all.wait().await);
}
