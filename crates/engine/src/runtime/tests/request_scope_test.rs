// Ported from RequestScopeTest.kt
use std::future::pending;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;

use cortenql_errors::throwable::{CancellationException, IllegalStateException, Kind, Throwable};
use tokio::sync::Notify;

use super::failure;
use crate::runtime::execution::request_scope::RequestScope;
use crate::runtime::value::{Outcome, Value};

/// Work that never ends by itself.
#[derive(Clone, Default)]
struct Work {
    started: Arc<Notify>,
    stopped: Arc<AtomicBool>,
}
impl Work {
    async fn run<T>(self) -> T {
        struct Stop(Arc<AtomicBool>);
        impl Drop for Stop {
            fn drop(&mut self) {
                self.0.store(true, Ordering::SeqCst);
            }
        }
        let _stop = Stop(self.stopped);
        self.started.notify_one();
        pending().await
    }
    /// Starts it in the scope, and waits until it runs.
    async fn start_in(&self, scope: &RequestScope) {
        scope.launch(self.clone().run());
        self.started.notified().await;
    }
    fn is_stopped(&self) -> bool {
        self.stopped.load(Ordering::SeqCst)
    }
}
fn error(message: &str) -> Throwable {
    IllegalStateException(message.into()).into()
}
async fn in_time<T>(future: impl std::future::Future<Output = T>) -> T {
    tokio::time::timeout(Duration::from_secs(10), future).await.expect("hangs")
}

#[tokio::test]
async fn work_stops_when_the_request_ends() {
    let results: [fn() -> Outcome<&'static str>; 3] =
        [|| Ok("success"), || Err(error("execution failed")), || Err(CancellationException::new("self-cancel").into())];
    for result in results {
        let (direct, nested) = (Work::default(), Work::default());
        let (first, second) = (direct.clone(), nested.clone());
        let actual = in_time(RequestScope::run(move |scope| async move {
            first.start_in(&scope).await;
            let inner = scope.clone();
            let (work, started) = (second.clone(), second.started.clone());
            scope.launch(async move {
                inner.launch(work.run());
                pending().await
            });
            started.notified().await;
            assert!(!first.is_stopped() && !second.is_stopped());
            result()
        }))
        .await;
        assert!(direct.is_stopped() && nested.is_stopped());
        match (result(), actual) {
            (Ok(expected), Ok(actual)) => assert_eq!(expected, actual),
            (Err(expected), Err(actual)) => assert_eq!(expected.to_string(), actual.to_string()),
            (expected, actual) => panic!("{expected:?} but {actual:?}"),
        }
    }
}

#[tokio::test]
async fn dropping_a_request_stops_its_work() {
    let work = Work::default();
    let (inner, started) = (work.clone(), work.started.clone());
    let request = tokio::spawn(RequestScope::run(move |scope| async move {
        scope.launch(inner.run());
        pending::<Outcome<()>>().await
    }));
    in_time(started.notified()).await;
    request.abort();
    in_time(async {
        while !work.is_stopped() {
            tokio::task::yield_now().await;
        }
    })
    .await;
}

#[tokio::test]
async fn work_of_a_finished_part_goes_on() {
    let work = Work::default();
    let inner = work.clone();
    in_time(RequestScope::run(move |scope| async move {
        let finish = Arc::new(Notify::new());
        let finished = finish.clone();
        let result = scope
            .run_part(|part| async move {
                inner.start_in(&part).await;
                part.start(async move {
                    finished.notified().await;
                    Ok("later")
                })
            })
            .await;
        scope.wait_for_cancelled_parts().await;
        finish.notify_one();
        assert_eq!("later", result.wait().await?);
        assert!(!scope.is_cancelled());
        Ok(())
    }))
    .await
    .unwrap();
    assert!(work.is_stopped());
}

#[tokio::test]
async fn a_dropped_part_stops_with_the_parts_in_it() {
    in_time(RequestScope::run(|scope| async move {
        let (outside, direct, nested) = (Work::default(), Work::default(), Work::default());
        outside.start_in(&scope).await;
        let in_part = scope.run_part(|part| {
            let (direct, nested) = (direct.clone(), nested.clone());
            async move {
                direct.start_in(&part).await;
                part.run_part(|inner| async move { nested.start_in(&inner).await }).await;
                pending::<()>().await
            }
        });
        assert!(tokio::time::timeout(Duration::from_millis(100), in_part).await.is_err());
        scope.wait_for_cancelled_parts().await;
        assert!(direct.is_stopped() && nested.is_stopped());
        assert!(!outside.is_stopped() && !scope.is_cancelled());
        assert_eq!("sibling", scope.start(async { Ok("sibling") }).wait().await?);
        Ok(())
    }))
    .await
    .unwrap();
}

#[tokio::test]
async fn a_panic_cancels_the_request_but_a_failure_does_not() {
    for in_part in [false, true] {
        let sibling = Work::default();
        let inner = sibling.clone();
        let result = in_time(RequestScope::run(move |scope| async move {
            inner.start_in(&scope).await;
            let failed = scope.start(async { Err::<(), _>(error("isolated failure")) });
            assert_eq!("isolated failure", (*failed.wait().await.unwrap_err()).to_string());
            assert!(!scope.is_cancelled());
            let broken = async { panic!("fatal background failure") };
            match in_part {
                true => scope.run_part(|part| async move { part.launch(broken) }).await,
                false => scope.launch(broken),
            }
            // The request stops although nothing waits for the panic.
            pending::<Outcome<()>>().await
        }))
        .await;
        let error = result.unwrap_err();
        assert!(
            error.kind() == Kind::Cancelled && format!("{error:?}").contains("fatal background failure"),
            "{error:?}"
        );
        assert!(sibling.is_stopped());
    }
}

#[tokio::test]
async fn a_request_within_a_request() {
    let work = Work::default();
    let inner = work.clone();
    let result = in_time(RequestScope::run(move |scope| async move {
        let nested = |scope: RequestScope| async move { scope.start(async { Ok("ok") }).wait().await };
        assert_eq!("ok", RequestScope::run(nested).await?);
        assert!(!scope.is_cancelled());

        let started = inner.started.clone();
        scope.launch(async move {
            RequestScope::run(move |nested| async move {
                inner.start_in(&nested).await;
                inner.started.notify_one();
                pending().await
            })
            .await
        });
        started.notified().await;
        Err::<(), _>(error("done"))
    }))
    .await;
    failure::<IllegalStateException>(result);
    assert!(work.is_stopped());
}

#[tokio::test]
async fn other_values_go_on_if_one_has_failed() {
    in_time(RequestScope::run(|scope| async move {
        let has_failed = Value::pending(async { Err(error("failed while pending")) });
        assert!(has_failed.clone().wait().await.is_err());
        let started = Arc::new(Notify::new());
        let notify = started.clone();
        let other = Value::pending(async move {
            notify.notify_one();
            Ok(())
        });
        assert!(matches!(scope.wait_all(&[has_failed, other]), Value::Failed(_)));
        started.notified().await;
        Ok(())
    }))
    .await
    .unwrap();
}

#[tokio::test]
async fn work_that_starts_after_the_request_is_cancelled() {
    let scope = in_time(RequestScope::run(|scope| async move { Ok(scope) })).await.unwrap();
    let late = scope.start(async { Ok("late") });
    assert!(in_time(late.wait()).await.unwrap_err().kind() == Kind::Cancelled);
}
