use std::future::Future;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use cortenql_errors::error::{Error, MessageError};
use cortenql_errors::types::InternalError;
use futures_util::future::{join, FutureExt};
use tokio::sync::Notify;

use super::*;
use crate::dataloader::request_tasks::{yield_now, RequestTasks};

/// Runs a test body as a tracked task, failing instead of hanging.
async fn run<T: Send + 'static>(body: impl Future<Output = T> + Send + 'static) -> T {
    let request = RequestTasks::default();
    tokio::time::timeout(Duration::from_secs(10), request.run(body)).await.expect("hangs")
}

/// Records the batches as `key` or `key@context`. Zero has no value, others load ten times the key. Any negative
/// key fails the whole batch.
#[derive(Clone, Default)]
struct Tens {
    batches: Arc<Mutex<Vec<Vec<String>>>>,
    is_immediate: bool,
}
impl Tens {
    fn batches(&self) -> Vec<Vec<String>> {
        lock(&self.batches).clone()
    }
}
impl BatchLoader for Tens {
    type Key = i32;
    type Value = i32;
    type Context = &'static str;
    type CacheKey = i32;

    fn load_batch(&self, batch: IndexMap<i32, &'static str>, _: CallId) -> BoxFuture<'_, Loaded<i32, i32>> {
        let show = |(key, context): (&i32, &&str)| format!("{key}{context}");
        lock(&self.batches).push(batch.iter().map(show).collect());
        async move {
            yield_now().await;
            if batch.keys().any(|key| *key < 0) {
                return Err(Error::message("negative"));
            }
            Ok(batch.into_keys().filter(|key| *key != 0).map(|key| (key, key * 10)).collect())
        }
        .boxed()
    }
    fn is_batching(&self) -> bool {
        !self.is_immediate
    }
    fn cache_key(&self, key: &i32) -> Option<i32> {
        Some(*key)
    }
}

#[tokio::test]
async fn loads_before_all_tasks_wait_are_a_batch() {
    let tens = Tens::default();
    let loader = DataLoader::new(tens.clone());
    let results = run(async move {
        let first = join_all([(1, "@a"), (0, "@b"), (1, "@c")].map(|(key, context)| loader.load(key, context))).await;
        // A cached key is not loaded again, whether it has a value or not.
        let second = join_all([0, 1, 2].map(|key| loader.load(key, ""))).await;
        [first, second].map(|results| results.into_iter().map(Result::unwrap).collect::<Vec<_>>())
    });
    assert_eq!([vec![Some(10), None, Some(10)], vec![None, Some(10), Some(20)]], results.await);
    assert_eq!(vec![vec!["1@a", "0@b"], vec!["2"]], tens.batches());
}

#[tokio::test]
async fn large_batches_are_split() {
    let tens = Tens::default();
    let loader = DataLoader::new(tens.clone());
    let count = 2 * MAX_BATCH_SIZE as i32 + 1;
    let results = run(async move { join_all((1..=count).map(|key| loader.load(key, ""))).await });
    assert!(results.await.into_iter().zip(1..).all(|(result, key)| result.unwrap() == Some(key * 10)));
    let sizes: Vec<_> = tens.batches().iter().map(Vec::len).collect();
    assert_eq!(vec![MAX_BATCH_SIZE, MAX_BATCH_SIZE, 1], sizes);
}

#[tokio::test]
async fn several_keys_are_loaded_at_once() {
    let tens = Tens::default();
    let loader = DataLoader::new(tens.clone());
    let show = |results: Vec<Result<Option<i32>, Error>>| results.into_iter().map(Result::ok).collect::<Vec<_>>();
    let results = run(async move {
        // Others that load at the same time are in the same batch, and share the results.
        let (first, other) = join(loader.load_all(vec![2, 0, 1, 2], &"@a"), loader.load(1, "@b")).await;
        let second = loader.load_all(vec![3, 1], &"@c").await;
        let failed = loader.load_all(vec![1, 4, -1], &"@d").await;
        (show(first), other.unwrap(), show(second), show(failed), loader.load_all(vec![], &"").await.len())
    })
    .await;
    let first = vec![Some(Some(20)), Some(None), Some(Some(10)), Some(Some(20))];
    assert_eq!((first, Some(10), vec![Some(Some(30)), Some(Some(10))], vec![Some(Some(10)), None, None], 0), results);
    assert_eq!(vec![vec!["2@a", "0@a", "1@a"], vec!["3@c"], vec!["4@d", "-1@d"]], tens.batches());
}

#[tokio::test]
async fn failures_are_for_the_whole_batch_and_not_cached() {
    let tens = Tens::default();
    let loader = DataLoader::new(tens.clone());
    run(async move {
        for result in join_all([1, -1].map(|key| loader.load(key, ""))).await {
            assert!(result.unwrap_err().is::<MessageError>());
        }
        assert_eq!(Some(10), loader.load(1, "").await.unwrap());
    })
    .await;
    assert_eq!(vec![vec!["1", "-1"], vec!["1"]], tens.batches());
}

#[tokio::test]
async fn a_batch_that_cannot_be_scheduled_fails_instead_of_hanging() {
    let loader = DataLoader::new(Tens::default());
    assert!(loader.load(1, "").await.unwrap_err().is::<InternalError>());
}

#[tokio::test]
async fn immediate_loads_are_only_cached() {
    let tens = Tens { is_immediate: true, ..Tens::default() };
    let loader = DataLoader::new(tens.clone());
    let results = join_all([1, 2, 1].map(|key| loader.load(key, ""))).await;
    assert_eq!(vec![Some(10), Some(20), Some(10)], results.into_iter().map(Result::unwrap).collect::<Vec<_>>());
    assert_eq!(vec![vec!["1"], vec!["2"]], tens.batches());
}

/// The caller that runs an immediate load can stop waiting, and others may still want the result.
#[tokio::test]
async fn a_dropped_load_is_made_again_for_those_who_share_it() {
    let tens = Tens { is_immediate: true, ..Tens::default() };
    let loader = DataLoader::new(tens.clone());
    let mut first = Box::pin(loader.load(1, "@first"));
    assert!((&mut first).now_or_never().is_none());
    let mut second = Box::pin(loader.load(1, "@second"));
    assert!((&mut second).now_or_never().is_none());
    drop(first);
    assert_eq!(Some(10), second.await.unwrap());
    assert_eq!(vec![vec!["1@first"], vec!["1@second"]], tens.batches());
}

/// Loads each key with another loader, after `before` was notified.
struct Nested {
    inner: DataLoader<Tens>,
    before: Arc<Notify>,
    calls: Arc<AtomicUsize>,
}
impl BatchLoader for Nested {
    type Key = i32;
    type Value = i32;
    type Context = ();
    type CacheKey = i32;

    fn load_batch(&self, batch: IndexMap<i32, ()>, _: CallId) -> BoxFuture<'_, Loaded<i32, i32>> {
        async move {
            self.calls.fetch_add(1, Ordering::SeqCst);
            self.before.notified().await;
            self.before.notify_one();
            let loads = batch.into_keys().map(|key| async move { Ok((key, self.inner.load(key, "").await?.unwrap())) });
            join_all(loads).await.into_iter().collect()
        }
        .boxed()
    }
    fn is_batching(&self) -> bool {
        true
    }
    fn cache_key(&self, key: &i32) -> Option<i32> {
        Some(*key)
    }
}

#[tokio::test]
async fn loads_from_and_during_a_batch() {
    let tens = Tens::default();
    let (before, calls) = (Arc::new(Notify::new()), Arc::new(AtomicUsize::new(0)));
    let nested = Nested { inner: DataLoader::new(tens.clone()), before: before.clone(), calls: calls.clone() };
    let loader = DataLoader::new(nested);
    let results = run(async move {
        let mut first = Box::pin(async { join(loader.load(1, ()), loader.load(2, ())).await });
        while calls.load(Ordering::SeqCst) == 0 {
            assert!((&mut first).now_or_never().is_none());
            tokio::task::yield_now().await;
        }
        // The first batch is running, so this one goes into another.
        let third = async {
            before.notify_one();
            loader.load(3, ()).await
        };
        let ((a, b), c) = join(first, third).await;
        assert_eq!(2, calls.load(Ordering::SeqCst));
        [a, b, c].map(|result| result.unwrap().unwrap())
    });
    assert_eq!([10, 20, 30], results.await);
    assert_eq!(3, tens.batches().iter().flatten().count());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn concurrent_loads_load_each_key_once() {
    let tens = Tens::default();
    let loader = DataLoader::new(tens.clone());
    let loads = (0..400).map(|index| {
        let loader = loader.clone();
        async move { assert_eq!(Some(index % 40 * 10 + 10), loader.load(index % 40 + 1, "").await.unwrap()) }
    });
    run(futures_util::future::join_all(loads)).await;
    assert_eq!(40, tens.batches().iter().flatten().count());
}
