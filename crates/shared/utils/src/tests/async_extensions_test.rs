// Ported from core/shared/utils/src/test/kotlin/viaduct/utils/collections/AsyncExtensionsTest.kt
use std::sync::atomic::{AtomicUsize, Ordering::SeqCst};
use std::sync::Arc;
use std::time::Duration;

use futures_util::{StreamExt, TryStreamExt};
use tokio::sync::{mpsc, Semaphore};
use tokio::time::{sleep, timeout};

use crate::async_extensions::{parallel_map, DEFAULT_PARALLEL_WORKERS};

const LIMIT: Duration = Duration::from_secs(5);

#[tokio::test]
async fn test_parallel_map() {
    let (started, mut inspection) = mpsc::unbounded_channel();
    let barrier = Arc::new(Semaphore::new(0));
    let gate = barrier.clone();
    let results = tokio::spawn(async move {
        parallel_map([1, 2, 3, 4], DEFAULT_PARALLEL_WORKERS, DEFAULT_PARALLEL_WORKERS, |it| {
            let (started, gate) = (started.clone(), gate.clone());
            async move {
                started.send(it).unwrap();
                gate.acquire().await.unwrap().forget();
                it
            }
        })
        .collect::<Vec<i32>>()
        .await
    });
    // All four run before any is allowed to finish.
    for _ in 0..4 {
        timeout(LIMIT, inspection.recv()).await.unwrap().unwrap();
    }
    barrier.add_permits(4);
    assert_eq!(vec![1, 2, 3, 4], timeout(LIMIT, results).await.unwrap().unwrap());
}

#[tokio::test]
async fn test_parallel_map_should_propagate_failures() {
    let result: Result<Vec<i32>, String> =
        parallel_map(0..4, 2, 2, |it| async move {
            if it == 3 {
                Err("Test!".to_owned())
            } else {
                Ok(it)
            }
        })
        .try_collect()
        .await;
    assert_eq!(Err("Test!".to_owned()), result);
}

#[tokio::test(flavor = "multi_thread")]
async fn test_parallel_map_should_limit_read_ahead() {
    let first = Arc::new(Semaphore::new(0));
    let second = Arc::new(Semaphore::new(0));
    let processed = Arc::new(AtomicUsize::new(0));
    let (a, b, p) = (first.clone(), second.clone(), processed.clone());
    let job = tokio::spawn(async move {
        parallel_map(0..100usize, 2, 20, |it| {
            let (a, b, p) = (a.clone(), b.clone(), p.clone());
            async move {
                if it == 0 {
                    a.acquire().await.unwrap().forget();
                }
                if it == 60 {
                    b.acquire().await.unwrap().forget();
                }
                p.fetch_add(1, SeqCst);
                it
            }
        })
        .collect::<Vec<usize>>()
        .await
    });
    let reaches = |n: usize| {
        let processed = processed.clone();
        async move {
            timeout(LIMIT, async {
                while processed.load(SeqCst) < n {
                    tokio::task::yield_now().await;
                }
            })
            .await
            .unwrap();
            // Confirm that no further items are processed.
            sleep(Duration::from_millis(20)).await;
            assert_eq!(n, processed.load(SeqCst));
        }
    };
    reaches(19).await;
    first.add_permits(1);
    reaches(79).await;
    second.add_permits(1);
    assert_eq!((0..100).collect::<Vec<_>>(), timeout(LIMIT, job).await.unwrap().unwrap());
    assert_eq!(100, processed.load(SeqCst));
}

/// Covers testParallelMapBuffered: a second pair starts only after the first is released.
#[tokio::test]
async fn test_parallel_map_limits_workers() {
    let (started, mut inspection) = mpsc::unbounded_channel();
    let barrier = Arc::new(Semaphore::new(0));
    let gate = barrier.clone();
    let results = tokio::spawn(async move {
        parallel_map([1, 2, 3, 4], 2, 2, |it| {
            let (started, gate) = (started.clone(), gate.clone());
            async move {
                started.send(it).unwrap();
                gate.acquire().await.unwrap().forget();
                it
            }
        })
        .collect::<Vec<i32>>()
        .await
    });
    for expected in [[1, 2], [3, 4]] {
        let a = timeout(LIMIT, inspection.recv()).await.unwrap().unwrap();
        let b = timeout(LIMIT, inspection.recv()).await.unwrap().unwrap();
        assert_eq!(expected, [a.min(b), a.max(b)]);
        tokio::task::yield_now().await;
        assert!(inspection.try_recv().is_err());
        barrier.add_permits(2);
    }
    assert_eq!(vec![1, 2, 3, 4], timeout(LIMIT, results).await.unwrap().unwrap());
}

#[test]
#[should_panic(expected = "should be greater than or equal to 2")]
fn read_ahead_must_cover_the_workers() {
    let _ = parallel_map([1], 2, 1, |it: i32| async move { it });
}
