// Ported from InternalDataLoaderTest.kt, BatchDispatchStrategyTest.kt and
// ImmediateDispatchStrategyTest.kt in core/shared/dataloader/src/test/kotlin/viaduct/dataloader
use std::collections::HashMap;
use std::future::Future;
use std::sync::atomic::{AtomicUsize, Ordering::SeqCst};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use cortenql_errors::throwable::{MessageException, Throwable};
use futures_util::future::{join_all, BoxFuture};
use tokio::sync::Semaphore;
use tokio::time::timeout;

use crate::dataloader::data_loader_instrumentation::{DataLoaderInstrumentation, DefaultInstrumentation, KeyContext};
use crate::dataloader::internal_data_loader::*;
use crate::dataloader::internal_dispatch_strategy::InternalDispatchStrategy;
use crate::dataloader::next_tick_dispatcher::{yield_now, NextTickDispatcher};
use crate::dataloader::tests::chained_data_loader_instrumentation_test::Recorder;

type Calls = Arc<Mutex<Vec<Vec<i32>>>>;
type Loader = InternalDataLoader<i32, i32, i32>;

const LIMIT: Duration = Duration::from_secs(10);

/// Runs a test body as a tracked task, failing instead of hanging.
async fn run<T: Send + 'static>(body: impl Future<Output = T> + Send + 'static) -> T {
    let dispatcher = NextTickDispatcher::new(Default::default());
    timeout(LIMIT, dispatcher.spawn(body)).await.expect("the test hung").unwrap()
}

/// Records the batches. Negative keys fail, zero has no value, others load ten times the key.
fn load_fn(calls: &Calls) -> GenericBatchLoadFn<i32, i32> {
    let calls = calls.clone();
    Arc::new(move |keys, _| {
        calls.lock().unwrap().push(keys.clone());
        let results = keys.iter().map(|k| match k {
            0 => Ok(None),
            k if *k < 0 => Err(Throwable::message(format!("bad {k}"))),
            k => Ok(Some(k * 10)),
        });
        let results: Vec<Try<i32>> = results.collect();
        Box::pin(async move { Ok(results) })
    })
}
fn batching(load: GenericBatchLoadFn<i32, i32>, options: DataLoaderOptions) -> Loader {
    let caching = options.caching_enabled;
    let strategy = InternalDispatchStrategy::batch_dispatch_strategy(
        load,
        next_tick_schedule_fn(),
        options,
        Arc::new(DefaultInstrumentation),
    );
    Loader::new(strategy, CacheKeys::identity(), caching)
}
fn immediate(load: GenericBatchLoadFn<i32, i32>) -> Loader {
    let strategy = InternalDispatchStrategy::immediate_dispatch_strategy(
        load,
        Arc::new(DefaultInstrumentation),
        Default::default(),
    );
    Loader::new(strategy, CacheKeys::identity(), true)
}
fn batches(calls: &Calls) -> Vec<Vec<i32>> {
    calls.lock().unwrap().clone()
}
fn message(result: Try<i32>) -> String {
    result.unwrap_err().downcast_ref::<MessageException>().unwrap().0.clone()
}

#[tokio::test]
async fn test_load_many_batches_distinct_keys_and_keeps_the_input_order() {
    run(async {
        let calls = Calls::default();
        let loader = batching(load_fn(&calls), Default::default());
        let values = loader.load_many(vec![1, 2, 1, 0, 3], vec![]).await.unwrap();
        assert_eq!(vec![Some(10), Some(20), Some(10), None, Some(30)], values);
        assert_eq!(vec![vec![1, 2, 0, 3]], batches(&calls));
    })
    .await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn test_simple_batching_across_tasks() {
    run(async {
        let calls = Calls::default();
        let loader = batching(load_fn(&calls), Default::default());
        let dispatcher = NextTickDispatcher::current().unwrap();
        let tasks = (1..=50).map(|i| {
            let loader = loader.clone();
            dispatcher.spawn(async move {
                // Tasks that are still working hold the batch open.
                for _ in 0..i % 7 {
                    yield_now().await;
                }
                loader.load(i, None).await.unwrap()
            })
        });
        let values: Vec<_> = join_all(tasks).await.into_iter().map(|r| r.unwrap()).collect();
        assert_eq!((1..=50).map(|i| Some(i * 10)).collect::<Vec<_>>(), values);
        let batches = batches(&calls);
        assert_eq!(1, batches.len(), "{batches:?}");
    })
    .await;
}

#[tokio::test]
async fn test_batch_size() {
    run(async {
        let calls = Calls::default();
        let options = DataLoaderOptions { max_batch_size: 2, ..Default::default() };
        let loader = batching(load_fn(&calls), options);
        loader.load_many(vec![1, 2, 3, 4, 5], vec![]).await.unwrap();
        let mut batches = batches(&calls);
        batches.sort();
        assert_eq!(vec![vec![1, 2], vec![3, 4], vec![5]], batches);
    })
    .await;
}

#[tokio::test]
async fn test_caching_and_clearing() {
    run(async {
        let calls = Calls::default();
        let loader = batching(load_fn(&calls), Default::default());
        for _ in 0..2 {
            loader.load_many(vec![1, 2], vec![]).await.unwrap();
        }
        loader.clear(&1);
        loader.load_many(vec![1, 2], vec![]).await.unwrap();
        loader.clear_all();
        loader.load_many(vec![1, 2], vec![]).await.unwrap();
        assert_eq!(vec![vec![1, 2], vec![1], vec![1, 2]], batches(&calls));
    })
    .await;
}

#[tokio::test]
async fn disabled_cache_does_not_share_in_flight_or_completed_results() {
    run(async {
        let calls = Calls::default();
        let options = DataLoaderOptions { caching_enabled: false, ..Default::default() };
        let loader = batching(load_fn(&calls), options);
        loader.load_many(vec![1, 1], vec![]).await.unwrap();
        loader.load(1, None).await.unwrap();
        assert_eq!(vec![vec![1, 1], vec![1]], batches(&calls));
    })
    .await;
}

#[tokio::test]
async fn test_cache_key_matching_and_candidates() {
    run(async {
        for with_candidates in [false, true] {
            let calls = Calls::default();
            let strategy = InternalDispatchStrategy::batch_dispatch_strategy(
                load_fn(&calls),
                next_tick_schedule_fn(),
                Default::default(),
                Arc::new(DefaultInstrumentation),
            );
            // A key can use the result of any larger key with the same last digit.
            let cache_keys = CacheKeys::<i32, i32> {
                cache_key: Arc::new(|k| *k),
                matches: Some(Arc::new(|new, old| new % 10 == old % 10 && new <= old)),
                match_candidate: with_candidates
                    .then(|| Arc::new(|k: &i32| (*k % 10) as u64) as Arc<dyn Fn(&i32) -> u64 + Send + Sync>),
            };
            let loader = Loader::new(strategy, cache_keys, true);
            assert_eq!(Some(210), loader.load(21, None).await.unwrap());
            assert_eq!(Some(210), loader.load(11, None).await.unwrap());
            assert_eq!(Some(310), loader.load(31, None).await.unwrap());
            assert_eq!(Some(120), loader.load(12, None).await.unwrap());
            loader.clear(&21);
            assert_eq!(Some(310), loader.load(11, None).await.unwrap());
            assert_eq!(vec![vec![21], vec![31], vec![12]], batches(&calls));
        }
    })
    .await;
}

#[test]
#[should_panic(expected = "cacheKeyMatchCandidateFn requires cacheKeyMatchFn")]
fn candidates_require_a_match_function() {
    let strategy = InternalDispatchStrategy::immediate_dispatch_strategy(
        load_fn(&Calls::default()),
        Arc::new(DefaultInstrumentation),
        Default::default(),
    );
    let cache_keys = CacheKeys { match_candidate: Some(Arc::new(|_| 0)), ..CacheKeys::identity() };
    Loader::new(strategy, cache_keys, true);
}

#[tokio::test]
async fn test_calling_loaders_from_loaders() {
    run(async {
        let calls = Calls::default();
        let inner = batching(load_fn(&calls), Default::default());
        let outer_calls = Calls::default();
        let recorded = outer_calls.clone();
        let outer = batching(
            Arc::new(move |keys, _| {
                recorded.lock().unwrap().push(keys.clone());
                let inner = inner.clone();
                Box::pin(async move {
                    let values = inner.load_many(keys, vec![]).await?;
                    Ok(values.into_iter().map(|v| Ok(v.map(|v| v + 1))).collect())
                })
            }),
            Default::default(),
        );
        assert_eq!(vec![Some(11), Some(21)], outer.load_many(vec![1, 2], vec![]).await.unwrap());
        assert_eq!((vec![vec![1, 2]], vec![vec![1, 2]]), (batches(&outer_calls), batches(&calls)));
    })
    .await;
}

#[tokio::test]
async fn test_a_load_during_dispatch_starts_a_new_batch() {
    run(async {
        let calls = Calls::default();
        let gate = Arc::new(Semaphore::new(0));
        let (recorded, g) = (calls.clone(), gate.clone());
        let loader = batching(
            Arc::new(move |keys, _| {
                recorded.lock().unwrap().push(keys.clone());
                let g = g.clone();
                Box::pin(async move {
                    if keys == [1] {
                        g.acquire().await.unwrap().forget();
                    }
                    Ok(keys.into_iter().map(|k| Ok(Some(k))).collect())
                })
            }),
            Default::default(),
        );
        let d = NextTickDispatcher::current().unwrap();
        let l = loader.clone();
        let first = d.spawn(async move { l.load(1, None).await });
        while batches(&calls).is_empty() {
            tokio::task::yield_now().await;
        }
        // The first batch is still running. The same key joins it, another key does not.
        let l = loader.clone();
        let same = d.spawn(async move { l.load(1, None).await });
        assert_eq!(Some(2), loader.load(2, None).await.unwrap());
        gate.add_permits(1);
        assert_eq!(Some(1), first.await.unwrap().unwrap());
        assert_eq!(Some(1), same.await.unwrap().unwrap());
        assert_eq!(vec![vec![1], vec![2]], batches(&calls));
    })
    .await;
}

#[tokio::test]
async fn test_per_key_errors_are_cached_only_when_enabled() {
    run(async {
        for enabled in [true, false] {
            let calls = Calls::default();
            let options = DataLoaderOptions { caching_exceptions_enabled: enabled, ..Default::default() };
            let loader = batching(load_fn(&calls), options);
            for _ in 0..2 {
                let (bad, good) = tokio::join!(loader.load(-1, None), loader.load(2, None));
                assert_eq!("bad -1", message(bad));
                assert_eq!(Some(20), good.unwrap(), "a failed key does not affect others");
            }
            let expected = if enabled { vec![vec![-1, 2]] } else { vec![vec![-1, 2], vec![-1]] };
            assert_eq!(expected, batches(&calls));
        }
    })
    .await;
}

#[tokio::test]
async fn test_a_failed_batch_fails_every_key_and_is_not_cached() {
    run(async {
        type Outcome = Result<Vec<Try<i32>>, Throwable>;
        let failures: Vec<(&str, Arc<dyn Fn() -> Outcome + Send + Sync>)> = vec![
            ("down", Arc::new(|| Err(Throwable::message("down")))),
            ("panicked", Arc::new(|| panic!("panicked"))),
            ("fewer results than keys", Arc::new(|| Ok(vec![Ok(Some(1))]))),
        ];
        for (expected, fail) in failures {
            let attempts = Arc::new(AtomicUsize::new(0));
            let a = attempts.clone();
            let loader = batching(
                Arc::new(move |keys, _| -> BoxFuture<'static, Outcome> {
                    let result = match a.fetch_add(1, SeqCst) {
                        0 => fail(),
                        _ => Ok(keys.into_iter().map(|k| Ok(Some(k))).collect()),
                    };
                    Box::pin(async move { result })
                }),
                Default::default(),
            );
            let (a, b) = tokio::join!(loader.load(1, None), loader.load(2, None));
            let failed = [a, b].into_iter().filter_map(Result::err).collect::<Vec<_>>();
            assert!(!failed.is_empty() && failed.iter().all(|e| e.to_string().contains(expected)));
            // Upstream keeps results that were delivered before the list ran out.
            assert_eq!(if expected.starts_with("fewer") { 1 } else { 2 }, failed.len());
            assert_eq!(vec![Some(1), Some(2)], loader.load_many(vec![1, 2], vec![]).await.unwrap());
        }
    })
    .await;
}

#[tokio::test]
async fn a_batch_that_cannot_be_scheduled_fails_instead_of_hanging() {
    let calls = Calls::default();
    let loader = batching(load_fn(&calls), Default::default());
    // Not inside a NextTickDispatcher.
    let e = timeout(LIMIT, loader.load(1, None)).await.unwrap().unwrap_err();
    assert!(e.to_string().contains("NextTickDispatcher"), "{e}");
    assert!(batches(&calls).is_empty());
    // The next caller starts a fresh batch instead of joining the dead one.
    run(async move { assert_eq!(Some(10), loader.load(1, None).await.unwrap()) }).await;
}

#[tokio::test]
async fn immediate_dispatch_loads_each_key_on_its_own_but_still_caches() {
    let calls = Calls::default();
    let loader = immediate(load_fn(&calls));
    assert_eq!(vec![Some(10), Some(20), Some(10)], loader.load_many(vec![1, 2, 1], vec![]).await.unwrap());
    assert_eq!(vec![vec![1], vec![2]], batches(&calls));
    let empty = immediate(Arc::new(|_, _| Box::pin(async { Ok(vec![]) })));
    assert_eq!(None, empty.load(1, None).await.unwrap());
}

#[tokio::test]
async fn a_cancelled_load_does_not_strand_callers_that_share_its_result() {
    let attempts = Arc::new(AtomicUsize::new(0));
    let a = attempts.clone();
    let loader = immediate(Arc::new(move |_, _| {
        let first = a.fetch_add(1, SeqCst) == 0;
        Box::pin(async move {
            if first {
                std::future::pending::<()>().await;
            }
            Ok(vec![Ok(Some(1))])
        })
    }));
    let l = loader.clone();
    let owner = tokio::spawn(async move { l.load(1, None).await });
    while attempts.load(SeqCst) == 0 {
        tokio::task::yield_now().await;
    }
    let l = loader.clone();
    let waiter = tokio::spawn(async move { l.load(1, None).await });
    tokio::task::yield_now().await;
    owner.abort();
    let failure = timeout(LIMIT, waiter).await.expect("stranded").unwrap().unwrap_err();
    assert!(failure.is_cancellation());
    assert_eq!(Some(1), loader.load(1, None).await.unwrap(), "the cancelled result was cached");
}

#[tokio::test]
async fn key_contexts_reach_the_load_function() {
    let seen = Arc::new(Mutex::new(HashMap::new()));
    let s = seen.clone();
    let loader = immediate(Arc::new(move |_, env| {
        for (k, context) in &env.key_contexts {
            let text = context.as_ref().map(|c| *c.downcast_ref::<&str>().unwrap());
            s.lock().unwrap().insert(*k, text);
        }
        Box::pin(async { Ok(vec![Ok(None)]) })
    }));
    let context: KeyContext = Arc::new("ctx");
    loader.load_many(vec![1, 2], vec![Some(context)]).await.unwrap();
    assert_eq!(HashMap::from([(1, Some("ctx")), (2, None)]), *seen.lock().unwrap());
}

#[tokio::test]
async fn test_instrumentation_sees_batches_once_and_cached_loads_individually() {
    run(async {
        let log = Arc::new(Mutex::new(Vec::new()));
        let recorder = Recorder { name: "i", log: log.clone() };
        let instrumentation: Arc<dyn DataLoaderInstrumentation> = Arc::new(recorder);
        let strategy = InternalDispatchStrategy::batch_dispatch_strategy(
            load_fn(&Calls::default()),
            next_tick_schedule_fn(),
            Default::default(),
            instrumentation,
        );
        let loader = Loader::new(strategy, CacheKeys::identity(), true);
        loader.load(1, None).await.unwrap();
        loader.load(1, None).await.unwrap();
        loader.load(-1, None).await.unwrap_err();
        assert_eq!(
            vec![
                "i add",
                "i begin",
                "i load",
                "i complete value", // loaded
                "i begin",
                "i complete value", // cached
                "i add",
                "i begin",
                "i load",
                "i complete error", // failed
            ],
            *log.lock().unwrap()
        );
    })
    .await;
}

#[tokio::test]
async fn mapped_functions_fill_in_missing_keys_and_spread_failures() {
    let load: MappedBatchLoadFn<i32, i32> = Arc::new(|keys, _| {
        Box::pin(async move {
            if keys.contains(&13) {
                return Err(Throwable::message("unlucky"));
            }
            Ok(HashMap::from([(1, Some(10))]))
        })
    });
    run(async move {
        let loader = batching(generic_batch_load_fn(load), Default::default());
        assert_eq!(vec![Some(10), None], loader.load_many(vec![1, 2], vec![]).await.unwrap());
        let (a, b) = tokio::join!(loader.load(13, None), loader.load(3, None));
        assert_eq!(("unlucky".to_owned(), "unlucky".to_owned()), (message(a), message(b)));
    })
    .await;
}

/// Covers testMaxBatchSizeThreadSafety and testConcurrentLoadsWithSomeDuplicateKeys.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn concurrent_loads_call_the_load_function_once_per_key() {
    run(async {
        for _ in 0..50 {
            let calls = Calls::default();
            let options = DataLoaderOptions { max_batch_size: 7, ..Default::default() };
            let loader = batching(load_fn(&calls), options);
            let d = NextTickDispatcher::current().unwrap();
            let tasks = (0..200).map(|i| {
                let loader = loader.clone();
                d.spawn(async move { (i % 40 + 1, loader.load(i % 40 + 1, None).await.unwrap()) })
            });
            for result in join_all(tasks).await {
                let (key, value) = result.unwrap();
                assert_eq!(Some(key * 10), value);
            }
            let batches = batches(&calls);
            assert!(batches.iter().all(|b| b.len() <= 7));
            let mut keys: Vec<i32> = batches.concat();
            keys.sort();
            assert_eq!((1..=40).collect::<Vec<_>>(), keys);
        }
    })
    .await;
}
