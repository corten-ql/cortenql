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
    assert_eq!(Some(2), Ready(2).wait().now_or_never().map(Result::unwrap));
    assert_eq!(Ready(1), Value::from_outcome(Ok(1)));
}

#[test]
fn failed_values() {
    let error = test_failure();
    let failed = Failed::<i32>(error.clone());
    assert_eq!(failed, Value::from_outcome(Err(error)));
    failure::<TestError>(failed.completed());
}

/// Clones share the result. A value that is done can be read without waiting.
#[tokio::test]
async fn pending_values() {
    let (complete, value) = pending();
    failure::<InternalError>(value.completed());
    complete.send(Ok(2)).unwrap();
    assert_eq!(2, value.clone().wait().await.unwrap());
    assert_eq!(2, value.completed().unwrap());
}

#[tokio::test]
async fn pending_failures() {
    let (complete, value) = pending();
    assert!(complete.send(Err(test_failure())).is_ok());
    failure::<TestError>(value.clone().wait().await);
    failure::<TestError>(value.completed());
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
