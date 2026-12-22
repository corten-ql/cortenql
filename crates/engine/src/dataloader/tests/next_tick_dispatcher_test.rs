// Ported from NextTickDispatcherTest.kt in core/shared/dataloader/src/test/kotlin/viaduct/dataloader
//
// Not ported: what is about its threads and its queue worker, since there are none.
use std::sync::{Arc, Mutex};
use std::time::Duration;

use tokio::sync::oneshot;
use tokio::time::timeout;

use crate::dataloader::next_tick_dispatcher::*;

const LIMIT: Duration = Duration::from_secs(5);

type Log = Arc<Mutex<Vec<&'static str>>>;
fn push(log: &Log, s: &'static str) {
    log.lock().unwrap().push(s);
}
fn log_next_tick(log: &Log, s: &'static str) {
    let log = log.clone();
    next_tick(async move { push(&log, s) }).unwrap();
}
/// Waits until the next tick.
async fn tick() {
    let (tx, rx) = oneshot::channel();
    next_tick(async { tx.send(()).unwrap() }).unwrap();
    rx.await.unwrap();
}
async fn run<T>(dispatcher: &NextTickDispatcher, main: impl std::future::Future<Output = T>) -> T {
    timeout(LIMIT, dispatcher.run(main)).await.expect("hangs")
}

#[tokio::test]
async fn a_tick_starts_once_every_task_waits() {
    let (d, log) = (NextTickDispatcher::default(), Log::default());
    run(&d, async {
        log_next_tick(&log, "tick");
        // More tasks than finish in one poll, and one that keeps yielding. They do not wait.
        for _ in 0..1000 {
            d.spawn(async {});
        }
        let other = log.clone();
        d.spawn(async move {
            for _ in 0..100 {
                yield_now().await;
            }
            push(&other, "other");
        });
        push(&log, "main");
        tick().await;
        // A task can wait for several ticks.
        tick().await;
    })
    .await;
    assert_eq!(vec!["main", "other", "tick"], *log.lock().unwrap());
}

#[tokio::test]
async fn a_task_can_wait_for_one_that_it_starts() {
    let d = NextTickDispatcher::default();
    let ((resume, resumed), (done, is_done)) = (oneshot::channel(), oneshot::channel());
    // With an idle task and a wake-up from outside, nothing else makes the request look for new tasks.
    d.spawn(std::future::pending());
    let inner = d.clone();
    d.spawn(async move {
        resumed.await.unwrap();
        let (started, wait) = oneshot::channel();
        inner.spawn(async { started.send(()).unwrap() });
        wait.await.unwrap();
        done.send(()).unwrap();
    });
    tokio::spawn(async { resume.send(()).unwrap() });
    run(&d, is_done).await.unwrap();
}

#[tokio::test]
async fn later_ticks_run_after_a_panic() {
    let (d, log) = (NextTickDispatcher::default(), Log::default());
    run(&d, async {
        next_tick(async { panic!("in a tick") }).unwrap();
        log_next_tick(&log, "ok");
        tick().await;
        log_next_tick(&log, "later");
        tick().await;
    })
    .await;
    assert_eq!(vec!["ok", "later"], *log.lock().unwrap());
}

#[tokio::test]
async fn nothing_is_left_when_the_request_ends() {
    let d = NextTickDispatcher::default();
    let guard = Arc::new(());
    let (waiting, registered) = (guard.clone(), guard.clone());
    let endless = async move {
        let _guard = waiting;
        std::future::pending::<()>().await;
    };
    run(&d, async {
        d.spawn(endless);
        tick().await;
        next_tick(async move { drop(registered) }).unwrap();
    })
    .await;
    // Too late.
    let late = guard.clone();
    d.spawn(async move { drop(late) });
    assert_eq!(1, Arc::strong_count(&guard));
}

#[tokio::test]
async fn a_nested_request_has_its_own_ticks() {
    let (outer, inner) = (NextTickDispatcher::default(), NextTickDispatcher::default());
    assert!(next_tick(async {}).is_err());
    run(&outer, async {
        assert!(outer.is_running_on_current_thread());
        inner
            .run(async {
                assert!(!outer.is_running_on_current_thread() && inner.is_running_on_current_thread());
                tick().await;
            })
            .await;
        assert!(outer.is_running_on_current_thread());
    })
    .await;
    assert!(!outer.is_running_on_current_thread());
}

/// Not upstream: starts and wakes tasks from other threads while the request is polled, where a lost wake-up
/// would stop the request.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn no_wake_up_from_another_thread_is_lost() {
    for _ in 0..500 {
        let d = NextTickDispatcher::default();
        let waits: Vec<_> = (0..8)
            .map(|_| {
                let (d, (tx, rx)) = (d.clone(), oneshot::channel());
                tokio::spawn(async move {
                    d.spawn(async {
                        tick().await;
                        tx.send(()).unwrap();
                    });
                });
                rx
            })
            .collect();
        run(&d, async {
            for wait in waits {
                wait.await.unwrap();
            }
        })
        .await;
    }
}
