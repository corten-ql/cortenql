//! Collects the loads of one tick into a batch, and caches the results by key.
//!
//! A [`BatchLoader`] says how to load keys, and [`DataLoader`] adds caching and batching.
#[cfg(test)]
mod tests;

use std::collections::HashMap;
use std::hash::Hash;
use std::sync::{Arc, Mutex, MutexGuard, OnceLock, PoisonError};

use apollo_compiler::collections::IndexMap;
use cortenql_errors::exceptions::result_of_module_call_async;
use cortenql_errors::throwable::{IllegalStateException, Throwable};
use futures_util::future::{join_all, BoxFuture};
use tokio::sync::SetOnce;

use crate::dataloader::next_tick_dispatcher::next_tick;
use crate::dataloader::waits::{CallId, Pending, Waits};

/// The most loads that go into one batch.
const MAX_BATCH_SIZE: usize = 1000;

/// The values of a batch by key, or the failure of all of it.
pub type Loaded<K, V> = Result<HashMap<K, V>, Throwable>;

/// Loads the values for a batch of keys.
pub trait BatchLoader: Send + Sync + 'static {
    /// What callers load by.
    type Key: Clone + Eq + Hash + Send + Sync + 'static;
    /// What a load gives. It is shared by all loads of a key, so it should be cheap to clone.
    type Value: Clone + Send + Sync + 'static;
    /// Where a load comes from. It travels with the key.
    type Context: Clone + Send + 'static;
    /// Finds the results that a key may share.
    type CacheKey: Eq + Hash + Send + 'static;

    /// Loads distinct keys. A key that is missing from the result has no value.
    ///
    /// If this loads something else and waits for it, the context of that load must give `call` as its `caller`.
    fn load_batch(
        &self,
        batch: IndexMap<Self::Key, Self::Context>,
        call: CallId,
    ) -> BoxFuture<'_, Loaded<Self::Key, Self::Value>>;
    /// The call of a loader that a load is for, if it is for one.
    fn caller(&self, _context: &Self::Context) -> Option<CallId> {
        None
    }
    /// Only loads with the same group go into one batch.
    fn group(&self, _context: &Self::Context) -> usize {
        0
    }
    /// What the key stands for, for error messages.
    fn describe(&self, key: &Self::Key) -> String;
    /// Whether loads are collected into batches. Otherwise each key is loaded on its own right away, which leaves
    /// only the caching.
    fn is_batching(&self) -> bool;
    /// The cache key. Only keys with the same one can share a result.
    fn cache_key(&self, key: &Self::Key) -> Self::CacheKey;
    /// Whether a new key can use the result of a cached one that has the same cache key. Called while the cache is
    /// locked, so it must not use the loader.
    fn can_share(&self, _new: &Self::Key, _cached: &Self::Key) -> bool {
        true
    }
}

/// The result of a load.
struct LoadResult<V> {
    /// Set once it is there: the value, if there is one, or `None` if the load was dropped.
    value: SetOnce<Option<Result<Option<V>, Throwable>>>,
    /// The call that loads it, once that has started.
    call: OnceLock<CallId>,
}
impl<V> LoadResult<V> {
    fn new() -> Self {
        Self { value: SetOnce::new(), call: OnceLock::new() }
    }
}
impl<V: Send + Sync> Pending for LoadResult<V> {
    fn running(&self) -> Option<CallId> {
        self.call.get().copied().filter(|_| !self.value.initialized())
    }
}
/// The cached results. There can be several for one cache key, see [`BatchLoader::can_share`].
type Cache<L> =
    HashMap<<L as BatchLoader>::CacheKey, Vec<(<L as BatchLoader>::Key, Arc<LoadResult<<L as BatchLoader>::Value>>)>>;

/// A [`BatchLoader`] with caching and batching. Clones share the cache.
pub struct DataLoader<L: BatchLoader>(Arc<Inner<L>>);

/// What the clones of a loader share.
struct Inner<L: BatchLoader> {
    loader: L,
    cache: Mutex<Cache<L>>,
    /// The loads that wait for the next tick.
    waiting: Mutex<Vec<Entry<L>>>,
    /// What the calls of this and other loaders wait for.
    waits: Arc<Waits>,
}

/// One load: the key, where it comes from and the result to set.
struct Entry<L: BatchLoader> {
    key: L::Key,
    context: L::Context,
    result: Arc<LoadResult<L::Value>>,
}

impl<L: BatchLoader> Clone for DataLoader<L> {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}

impl<L: BatchLoader> DataLoader<L> {
    /// A loader with an empty cache, which lives as long as the loader. Loaders whose loads can wait for each other
    /// must have the same `waits`.
    pub fn new(loader: L, waits: Arc<Waits>) -> Self {
        Self(Arc::new(Inner { loader, cache: Mutex::default(), waiting: Mutex::default(), waits }))
    }

    /// Loads one key. `None` if the loader has no value for it.
    ///
    /// Loads that are made in the same tick go into one batch. A key that was loaded before, or is loading, shares
    /// that result. The failure of a batch is never cached. Fails if the load is for a call that the key waits for.
    ///
    /// A call can also need a key of its own batch, while loading that one does not need the call. So the key is loaded
    /// again on its own then. If it does need the call, that load fails.
    pub async fn load(&self, key: L::Key, context: L::Context) -> Result<Option<L::Value>, Throwable> {
        loop {
            let (mut result, mut is_new) = self.0.find_or_create(&key);
            let caller = self.0.loader.caller(&context);
            if caller.is_some() && result.running() == caller {
                (result, is_new) = (Arc::new(LoadResult::new()), true);
            }
            let waiting = caller.map(|caller| self.0.waits.wait(caller, result.clone()).ok_or(()));
            let Ok(_waiting) = waiting.transpose() else { return Err(self.0.circle(&key)) };
            if is_new {
                self.start(Entry { key: key.clone(), context: context.clone(), result: result.clone() }).await;
            }
            // If another caller made the load and was dropped, this one has to load the key itself.
            if let Some(result) = result.value.wait().await {
                return result.clone();
            }
        }
    }

    /// Loads the entry now, or registers it for the next tick.
    async fn start(&self, entry: Entry<L>) {
        if !self.0.loader.is_batching() {
            return self.0.load(vec![entry]).await;
        }
        let is_first = {
            let mut waiting = lock(&self.0.waiting);
            waiting.push(entry);
            waiting.len() == 1
        };
        if !is_first {
            return;
        }
        let inner = self.0.clone();
        let scheduled = next_tick(async move {
            let mut groups: IndexMap<usize, Vec<_>> = IndexMap::default();
            for entry in std::mem::take(&mut *lock(&inner.waiting)) {
                groups.entry(inner.loader.group(&entry.context)).or_default().push(entry);
            }
            let mut batches = Vec::with_capacity(groups.len());
            for mut waiting in groups.into_values() {
                while waiting.len() > MAX_BATCH_SIZE {
                    let rest = waiting.split_off(MAX_BATCH_SIZE);
                    batches.push(inner.load(std::mem::replace(&mut waiting, rest)));
                }
                batches.push(inner.load(waiting));
            }
            join_all(batches).await;
        });
        if let Err(failure) = scheduled {
            // Nothing will ever load these.
            let entries = std::mem::take(&mut *lock(&self.0.waiting));
            let results = entries.into_iter().map(|entry| (entry.key, entry.result)).collect();
            Loading { inner: &self.0, results }.fail(&failure);
        }
    }
}

impl<L: BatchLoader> Inner<L> {
    /// The shared result for a key, and whether it was just created.
    fn find_or_create(&self, key: &L::Key) -> (Arc<LoadResult<L::Value>>, bool) {
        let cache_key = self.loader.cache_key(key);
        let mut cache = lock(&self.cache);
        let results = cache.entry(cache_key).or_default();
        if let Some((_, result)) = results.iter().find(|(cached, _)| self.loader.can_share(key, cached)) {
            return (result.clone(), false);
        }
        let result = Arc::new(LoadResult::new());
        results.push((key.clone(), result.clone()));
        (result, true)
    }

    /// The failure of a load that would wait for itself.
    fn circle(&self, key: &L::Key) -> Throwable {
        let what = self.loader.describe(key);
        let message =
            format!("{what} cannot be loaded here, because loading it waits for this: they would wait forever");
        IllegalStateException(message).into()
    }

    /// Forgets results, so that the next load of their keys starts again.
    fn evict(&self, results: &[(L::Key, Arc<LoadResult<L::Value>>)]) {
        let mut cache = lock(&self.cache);
        for (key, result) in results {
            if let Some(cached) = cache.get_mut(&self.loader.cache_key(key)) {
                cached.retain(|(_, other)| !Arc::ptr_eq(other, result));
            }
        }
    }

    /// Loads the entries with one call of the loader and sets their results.
    async fn load(&self, entries: Vec<Entry<L>>) {
        let call = self.waits.new_call();
        for entry in &entries {
            let _ = entry.result.call.set(call);
        }
        let results = entries.iter().map(|entry| (entry.key.clone(), entry.result.clone())).collect();
        let mut loading = Loading { inner: self, results };
        let batch = entries.into_iter().map(|entry| (entry.key, entry.context)).collect();
        // The inner block also covers a loader that panics before it returns its future.
        match result_of_module_call_async(async { self.loader.load_batch(batch, call).await }).await {
            Ok(values) => {
                for (key, result) in std::mem::take(&mut loading.results) {
                    let _ = result.value.set(Some(Ok(values.get(&key).cloned())));
                }
            }
            Err(failure) => loading.fail(&failure),
        }
    }
}

/// The results that a load has to set. If it is dropped before that, those who share them load again.
struct Loading<'a, L: BatchLoader> {
    inner: &'a Inner<L>,
    results: Vec<(L::Key, Arc<LoadResult<L::Value>>)>,
}
impl<L: BatchLoader> Loading<'_, L> {
    /// Fails all results.
    fn fail(mut self, failure: &Throwable) {
        self.finish(|| Some(Err(failure.clone())));
    }
    /// Sets all results. They leave the cache first, so that a caller that continues can retry.
    fn finish(&mut self, outcome: impl Fn() -> Option<Result<Option<L::Value>, Throwable>>) {
        let results = std::mem::take(&mut self.results);
        self.inner.evict(&results);
        for (_, result) in results {
            let _ = result.value.set(outcome());
        }
    }
}
impl<L: BatchLoader> Drop for Loading<'_, L> {
    fn drop(&mut self) {
        self.finish(|| None);
    }
}

/// Locks a mutex, also if a thread panicked while it held the lock.
fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}
