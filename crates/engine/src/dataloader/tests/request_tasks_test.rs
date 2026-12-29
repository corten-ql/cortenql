use std::sync::{Arc, Mutex};
use std::time::Duration;

use tokio::sync::oneshot;
use tokio::time::timeout;

use crate::dataloader::request_tasks::*;

const LIMIT: Duration = Duration::from_secs(5);

type Log = Arc<Mutex<Vec<&'static str>>>;
fn push(log: &Log, s: &'static str) {
    log.lock().unwrap().push(s);
}
fn log_when_all_wait(log: &Log, s: &'static str) {
    let log = log.clone();
    when_all_wait(async move { push(&log, s) }).unwrap();
}
/// Waits until all tasks wait.
async fn all_wait() {
    let (tx, rx) = oneshot::channel();
    when_all_wait(async { tx.send(()).unwrap() }).unwrap();
    rx.await.unwrap();
}
async fn run<T>(tasks: &RequestTasks, main: impl std::future::Future<Output = T>) -> T {
    timeout(LIMIT, tasks.run(main)).await.expect("hangs")
}

#[tokio::test]
async fn what_is_registered_starts_once_every_task_waits() {
    let (d, log) = (RequestTasks::default(), Log::default());
    run(&d, async {
        log_when_all_wait(&log, "registered");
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
        all_wait().await;
        // A task can do that several times.
        all_wait().await;
    })
    .await;
    assert_eq!(vec!["main", "other", "registered"], *log.lock().unwrap());
}

#[tokio::test]
async fn a_task_can_wait_for_one_that_it_starts() {
    let d = RequestTasks::default();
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
async fn others_run_after_a_panic() {
    let (d, log) = (RequestTasks::default(), Log::default());
    run(&d, async {
        when_all_wait(async { panic!("in a registered task") }).unwrap();
        log_when_all_wait(&log, "ok");
        all_wait().await;
        log_when_all_wait(&log, "later");
        all_wait().await;
    })
    .await;
    assert_eq!(vec!["ok", "later"], *log.lock().unwrap());
}

#[tokio::test]
async fn nothing_is_left_when_the_request_ends() {
    let d = RequestTasks::default();
    let guard = Arc::new(());
    let (waiting, registered) = (guard.clone(), guard.clone());
    let endless = async move {
        let _guard = waiting;
        std::future::pending::<()>().await;
    };
    run(&d, async {
        d.spawn(endless);
        all_wait().await;
        when_all_wait(async move { drop(registered) }).unwrap();
    })
    .await;
    // Too late.
    let late = guard.clone();
    d.spawn(async move { drop(late) });
    assert_eq!(1, Arc::strong_count(&guard));
}

#[tokio::test]
async fn a_nested_request_has_its_own_tasks() {
    let (outer, inner) = (RequestTasks::default(), RequestTasks::default());
    assert!(when_all_wait(async {}).is_err());
    run(&outer, async {
        assert!(outer.is_running_on_current_thread());
        inner
            .run(async {
                assert!(!outer.is_running_on_current_thread() && inner.is_running_on_current_thread());
                all_wait().await;
            })
            .await;
        assert!(outer.is_running_on_current_thread());
    })
    .await;
    assert!(!outer.is_running_on_current_thread());
}

/// Starts and wakes tasks from other threads while the request is polled, where a lost wake-up
/// would stop the request.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn no_wake_up_from_another_thread_is_lost() {
    for _ in 0..500 {
        let d = RequestTasks::default();
        let waits: Vec<_> = (0..8)
            .map(|_| {
                let (d, (tx, rx)) = (d.clone(), oneshot::channel());
                tokio::spawn(async move {
                    d.spawn(async {
                        all_wait().await;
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
