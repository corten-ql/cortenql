// Ported from ValueTest.kt, with tests of the same method combined.
use cortenql_errors::error::Error;
use cortenql_errors::types::InternalError;
use futures_util::future::FutureExt;
use tokio::sync::oneshot;

use super::{failure, TestError};
use crate::runtime::value::Outcome;
use crate::runtime::value::Value::{self, Failed, Pending, Ready};

fn test_failure() -> Error {
    TestError.into()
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
    assert_eq!(1, Ready(1).completed().unwrap());
    assert_eq!(Ready(6), Ready(2).map(|v| Ok(v * 3)).unwrap());
    assert_eq!(Ready(6), Ready(2).and_then(|v| Ok(Ready(v * 3))).unwrap());
    assert_eq!(Ready(6), Ready(2).then(|v| Ok(Ready(v? * 3))).unwrap());
    assert_eq!(Some(2), Ready(2).wait().now_or_never().map(Result::unwrap));
    assert_eq!(Ready(1), Value::from_outcome(Ok(1)));
}

/// The failure of a callback goes to the caller, not into the value.
#[test]
fn callback_failures_of_ready_values() {
    failure::<TestError>(Ready(2).map(|_| Err::<i32, _>(test_failure())));
    failure::<TestError>(Ready(2).and_then(|_| Err::<Value<i32>, _>(test_failure())));
    failure::<TestError>(Ready(2).then(|_| Err::<Value<i32>, _>(test_failure())));
    let failed = || Failed::<i32>(Error::message("original"));
    failure::<TestError>(failed().then(|_| Err::<Value<i32>, _>(test_failure())));
}

#[test]
fn failed_values() {
    let error = test_failure();
    let failed = Failed::<i32>(error.clone());
    assert_eq!(failed, Value::from_outcome(Err(error)));
    failure::<TestError>(failed.completed());
    assert_eq!(failed, failed.clone().map(|_| -> Outcome<i32> { panic!("failed") }).unwrap());
    assert_eq!(failed, failed.clone().and_then(|_| -> Outcome<Value<i32>> { panic!("failed") }).unwrap());
    let continued = failed.then(|outcome| {
        assert!(outcome.unwrap_err().is::<TestError>());
        Ok(Ready(3))
    });
    assert_eq!(Ready(3), continued.unwrap());
}

#[tokio::test]
async fn pending_values() {
    let (complete, value) = pending();
    failure::<InternalError>(value.completed());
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
    complete.send(Ok(2)).unwrap();
    for value in derived {
        assert!(matches!(value, Pending(_)));
        assert_eq!(6, value.wait().await.unwrap());
    }
    for value in failing {
        failure::<TestError>(value.wait().await);
    }
    // What is derived from a value that is done is ready at once.
    assert_eq!(2, value.completed().unwrap());
    assert_eq!(Ready(6), value.map(|v| Ok(v * 3)).unwrap());
}

#[tokio::test]
async fn pending_failures() {
    let (complete, value) = pending();
    let continued = value.clone().then(|outcome| {
        assert!(outcome.unwrap_err().is::<TestError>());
        Ok(Ready(3))
    });
    let skipped = value.and_then(|_| -> Outcome<Value<i32>> { panic!("failed") }).unwrap();
    assert!(complete.send(Err(test_failure())).is_ok());
    assert_eq!(3, continued.unwrap().wait().await.unwrap());
    failure::<TestError>(skipped.wait().await);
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
    failure::<TestError>(all.wait().await);
}
