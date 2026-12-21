// Ported from NextTickDispatcherTest.kt and NextTickDispatcherMetricsTest.kt in
// core/shared/dataloader/src/test/kotlin/viaduct/dataloader
//
// Not ported: the case of a queue worker that cannot start, since there is no worker.
use std::sync::{Arc, Mutex};
use std::time::Duration;

use tokio::sync::{oneshot, Notify};
use tokio::time::timeout;

use crate::dataloader::next_tick_dispatcher::*;
use crate::deferred::job::{cancellation, Job};

const LIMIT: Duration = Duration::from_secs(5);

type Log = Arc<Mutex<Vec<&'static str>>>;
fn push(log: &Log, s: &'static str) {
    log.lock().unwrap().push(s);
}
fn log_next_tick(log: &Log, s: &'static str) {
    let log = log.clone();
    next_tick(Box::new(move |_| {
        push(&log, s);
        Box::pin(async {})
    }))
    .unwrap();
}
/// Waits until the dispatcher has nothing queued or running.
async fn settle(d: &NextTickDispatcher) {
    timeout(LIMIT, async {
        while !format!("{d:?}").contains("running=0)") {
            tokio::task::yield_now().await;
        }
    })
    .await
    .unwrap();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn callbacks_run_once_every_task_is_suspended() {
    let d = NextTickDispatcher::new(None);
    let log = Log::default();
    let (l, d2) = (log.clone(), d.clone());
    let task = d.spawn(async move {
        log_next_tick(&l, "tick");
        // Other tasks that keep yielding are not suspended.
        let l2 = l.clone();
        let other = d2.spawn(async move {
            for _ in 0..100 {
                yield_now().await;
            }
            push(&l2, "other");
        });
        push(&l, "main");
        other.await.unwrap();
    });
    timeout(LIMIT, task).await.unwrap().unwrap();
    settle(&d).await;
    assert_eq!(vec!["main", "other", "tick"], *log.lock().unwrap());
}

#[tokio::test]
async fn a_task_waiting_for_its_own_tick_is_resumed_by_it() {
    let d = NextTickDispatcher::new(None);
    let task = d.spawn(async {
        let mut ticks = Vec::new();
        for _ in 0..3 {
            let (tx, rx) = oneshot::channel();
            next_tick(Box::new(|context| {
                Box::pin(async move {
                    let _ = tx.send(context.tick_index);
                })
            }))
            .unwrap();
            ticks.push(rx.await.unwrap());
        }
        ticks
    });
    let ticks = timeout(LIMIT, task).await.unwrap().unwrap();
    assert!(ticks.is_sorted() && ticks[0] < ticks[2], "{ticks:?}");
}

#[tokio::test]
async fn later_ticks_run_after_a_panic() {
    let d = NextTickDispatcher::new(None);
    let log = Log::default();
    // A task that panics still counts as finished.
    let l = log.clone();
    let failed = d.spawn(async move {
        next_tick(Box::new(|_| panic!("sync"))).unwrap();
        next_tick(Box::new(|_| Box::pin(async { panic!("async") }))).unwrap();
        log_next_tick(&l, "ok");
        panic!("task");
    });
    assert!(failed.await.is_err());
    settle(&d).await;
    let l = log.clone();
    d.spawn(async move { log_next_tick(&l, "later") }).await.unwrap();
    settle(&d).await;
    assert_eq!(vec!["ok", "later"], *log.lock().unwrap());
}

#[tokio::test]
async fn cancelling_one_request_stops_its_callbacks_while_another_keeps_working() {
    struct OnDrop(Arc<Notify>);
    impl Drop for OnDrop {
        fn drop(&mut self) {
            self.0.notify_one();
        }
    }
    let job = Job::supervisor(None);
    let first = NextTickDispatcher::new(Some(job.clone()));
    let second = NextTickDispatcher::new(Some(Job::supervisor(None)));
    let (started, stopped) = (Arc::new(Notify::new()), Arc::new(Notify::new()));
    let (s, guard) = (started.clone(), OnDrop(stopped.clone()));
    first
        .spawn(async move {
            next_tick(Box::new(move |_| {
                Box::pin(async move {
                    let _guard = guard;
                    s.notify_one();
                    std::future::pending::<()>().await;
                })
            }))
            .unwrap();
        })
        .await
        .unwrap();
    timeout(LIMIT, started.notified()).await.unwrap();
    job.cancel(cancellation("request"));
    timeout(LIMIT, stopped.notified()).await.unwrap();

    let log = Log::default();
    for (d, name) in [(&first, "first"), (&second, "second")] {
        let l = log.clone();
        d.spawn(async move { log_next_tick(&l, name) }).await.unwrap();
        settle(d).await;
    }
    assert_eq!(vec!["second"], *log.lock().unwrap());
}

#[tokio::test]
async fn aborted_tasks_do_not_hold_up_the_tick() {
    let d = NextTickDispatcher::new(None);
    let (tx, rx) = oneshot::channel();
    d.next_tick(Box::new(|_| {
        Box::pin(async move {
            let _ = tx.send(());
        })
    }));
    // Aborted before its first poll on this single-threaded runtime.
    d.spawn(std::future::pending::<()>()).abort();
    timeout(LIMIT, rx).await.unwrap().unwrap();
}

#[tokio::test]
async fn a_task_runs_only_on_its_own_dispatcher() {
    let (a, b) = (NextTickDispatcher::new(None), NextTickDispatcher::new(None));
    assert!(!a.is_running_on_current_thread());
    let (a2, b2) = (a.clone(), b.clone());
    a.spawn(async move {
        assert!(a2.is_running_on_current_thread());
        assert!(!b2.is_running_on_current_thread());
    })
    .await
    .unwrap();
    assert!(next_tick(Box::new(|_| Box::pin(async {}))).is_err());
}

/// Not upstream: hammers the wake-during-poll window, where a lost or extra count would end
/// the tick early or never.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn concurrent_wake_ups_neither_lose_nor_duplicate_ticks() {
    let d = NextTickDispatcher::new(None);
    for _ in 0..500 {
        let tasks: Vec<_> = (0..8)
            .map(|_| {
                d.spawn(async {
                    let (tx, rx) = oneshot::channel();
                    next_tick(Box::new(|_| {
                        Box::pin(async move {
                            let _ = tx.send(());
                        })
                    }))
                    .unwrap();
                    yield_now().await;
                    rx.await.unwrap();
                })
            })
            .collect();
        for task in tasks {
            timeout(LIMIT, task).await.expect("a tick was lost").unwrap();
        }
    }
    settle(&d).await;
}
