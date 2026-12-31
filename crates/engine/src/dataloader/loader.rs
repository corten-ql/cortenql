//! Collects the loads that are made before all tasks of a request wait into a batch, and caches the results by key.
//!
//! A [`BatchLoader`] says how to load keys, and [`DataLoader`] adds caching and batching.
#[cfg(test)]
mod tests;

use std::collections::hash_map::Entry as CacheEntry;
use std::collections::HashMap;
use std::hash::Hash;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, OnceLock, PoisonError};

use apollo_compiler::collections::IndexMap;
use cortenql_errors::error::Error;
use cortenql_errors::types::result_of_module_call_async;
use futures_util::future::{join_all, BoxFuture};
use tokio::sync::SetOnce;

use crate::dataloader::request_tasks::when_all_wait;

/// The most loads that go into one batch.
const MAX_BATCH_SIZE: usize = 1000;

/// One call of a batch loader. No two calls of a process have the same one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CallId(u64);
impl CallId {
    pub(crate) fn new() -> Self {
        static LAST: AtomicU64 = AtomicU64::new(0);
        Self(LAST.fetch_add(1, Ordering::Relaxed))
    }
}

/// The values of a batch by key, or the failure of all of it.
pub type Loaded<K, V> = Result<IndexMap<K, V>, Error>;

/// Loads the values for a batch of keys.
pub trait BatchLoader: Send + Sync + 'static {
    /// What callers load by.
    type Key: Clone + Eq + Hash + Send + Sync + 'static;
    /// What a load gives. It is shared by all loads of a key, so it should be cheap to clone.
    type Value: Clone + Send + Sync + 'static;
    /// Where a load comes from. It travels with the key.
    type Context: Clone + Send + 'static;
    /// Finds the result that keys share.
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
    /// Whether loads are collected into batches. Otherwise each key is loaded on its own right away, which leaves
    /// only the caching.
    fn is_batching(&self) -> bool;
    /// The cache key. Keys with the same one share a result. `None` if the key shares it with no other.
    fn cache_key(&self, key: &Self::Key) -> Option<Self::CacheKey>;
}

/// The result of a load.
struct LoadResult<V> {
    /// Set once it is there: the value, if there is one, or `None` if the load was dropped.
    value: SetOnce<Option<Result<Option<V>, Error>>>,
    /// The call that loads it, once that has started.
    call: OnceLock<CallId>,
}
impl<V> LoadResult<V> {
    fn new() -> Self {
        Self { value: SetOnce::new(), call: OnceLock::new() }
    }
    /// The call that is working on it. `None` before it starts and after it is done.
    fn running(&self) -> Option<CallId> {
        self.call.get().copied().filter(|_| !self.value.initialized())
    }
}

/// What a caller of the loader gets for a key.
struct Found<V> {
    /// The result to wait for.
    result: Arc<LoadResult<V>>,
    /// Whether nobody loads it yet, so that this caller has to start the load.
    is_new: bool,
}
impl<V> Found<V> {
    fn new() -> Self {
        Self { result: Arc::new(LoadResult::new()), is_new: true }
    }
}

type Cache<L> = HashMap<<L as BatchLoader>::CacheKey, Arc<LoadResult<<L as BatchLoader>::Value>>>;

/// A [`BatchLoader`] with caching and batching. Clones share the cache.
pub struct DataLoader<L: BatchLoader> {
    inner: Arc<Inner<L>>,
}

/// What the clones of a loader share.
struct Inner<L: BatchLoader> {
    loader: L,
    cache: Mutex<Cache<L>>,
    /// The loads that wait for the next batch.
    waiting: Mutex<Vec<Entry<L>>>,
}

/// One load: the key, where it comes from and the result to set.
struct Entry<L: BatchLoader> {
    key: L::Key,
    context: L::Context,
    result: Arc<LoadResult<L::Value>>,
}

impl<L: BatchLoader> Clone for DataLoader<L> {
    fn clone(&self) -> Self {
        Self { inner: self.inner.clone() }
    }
}

impl<L: BatchLoader> DataLoader<L> {
    /// A loader with an empty cache, which lives as long as the loader.
    pub fn new(loader: L) -> Self {
        Self { inner: Arc::new(Inner { loader, cache: Mutex::default(), waiting: Mutex::default() }) }
    }

    /// Loads one key. `None` if the loader has no value for it.
    ///
    /// Loads that are made before all tasks of the request wait go into one batch. A key that was loaded before, or is
    /// loading, shares that result. The failure of a batch is never cached.
    ///
    /// A call can also need a key of its own batch, while loading that one does not need the call. So the key is loaded
    /// again on its own then. If it does need the call, both wait until the time of the request is over.
    pub async fn load(&self, key: L::Key, context: L::Context) -> Result<Option<L::Value>, Error> {
        loop {
            let Found { result, is_new } = self.inner.result_for(&key, &context);
            if is_new {
                self.start(Entry { key: key.clone(), context: context.clone(), result: result.clone() }).await;
            }
            // If another caller made the load and was dropped, this one has to load the key itself.
            if let Some(result) = result.value.wait().await {
                return result.clone();
            }
        }
    }

    /// Like `load` for several keys from the same place, with the results in their order. The loader must be batching.
    pub async fn load_all(&self, keys: Vec<L::Key>, context: &L::Context) -> Vec<Result<Option<L::Value>, Error>> {
        let mut entries = Vec::with_capacity(keys.len());
        let mut results = Vec::with_capacity(keys.len());
        for key in &keys {
            let Found { result, is_new } = self.inner.result_for(key, context);
            if is_new {
                entries.push(Entry { key: key.clone(), context: context.clone(), result: result.clone() });
            }
            results.push(result);
        }
        self.start_all(entries).await;
        let mut values = Vec::with_capacity(keys.len());
        for (key, result) in keys.into_iter().zip(results) {
            let known = result.value.wait().await.clone();
            values.push(match known {
                Some(value) => value,
                // Another caller made the load and was dropped.
                None => self.load(key, context.clone()).await,
            });
        }
        values
    }

    /// Loads the entry now, or registers it for the next batch.
    async fn start(&self, entry: Entry<L>) {
        if !self.inner.loader.is_batching() {
            return self.inner.load(vec![entry]).await;
        }
        self.start_all(vec![entry]).await;
    }
    /// Registers the entries for the next batch. The loader must be batching.
    async fn start_all(&self, entries: Vec<Entry<L>>) {
        if entries.is_empty() {
            return;
        }
        let is_first = {
            let mut waiting = lock(&self.inner.waiting);
            let is_first = waiting.is_empty();
            waiting.extend(entries);
            is_first
        };
        if !is_first {
            return;
        }
        let inner = self.inner.clone();
        let scheduled = when_all_wait(async move {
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
            let entries = std::mem::take(&mut *lock(&self.inner.waiting));
            let results = entries.into_iter().map(|entry| Unset { key: entry.key, result: entry.result }).collect();
            Loading { inner: &self.inner, results }.fail(&failure);
        }
    }
}

impl<L: BatchLoader> Inner<L> {
    /// The result to wait for. A call that is loading the key itself
    /// gets a new result, because it would wait for itself otherwise.
    fn result_for(&self, key: &L::Key, context: &L::Context) -> Found<L::Value> {
        let found = self.find_or_create(key);
        let caller = self.loader.caller(context);
        if caller.is_some() && found.result.running() == caller {
            return Found::new();
        }
        found
    }

    /// The shared result for a key.
    fn find_or_create(&self, key: &L::Key) -> Found<L::Value> {
        let Some(cache_key) = self.loader.cache_key(key) else { return Found::new() };
        match lock(&self.cache).entry(cache_key) {
            CacheEntry::Occupied(cached) => Found { result: cached.get().clone(), is_new: false },
            CacheEntry::Vacant(free) => {
                let found = Found::new();
                free.insert(found.result.clone());
                found
            }
        }
    }

    /// Forgets results, so that the next load of their keys starts again.
    fn evict(&self, results: &[Unset<L>]) {
        let mut cache = lock(&self.cache);
        for Unset { key, result } in results {
            let Some(cache_key) = self.loader.cache_key(key) else { continue };
            // A load that a call needed of its own batch is not in the cache.
            if cache.get(&cache_key).is_some_and(|cached| Arc::ptr_eq(cached, result)) {
                cache.remove(&cache_key);
            }
        }
    }

    /// Loads the entries with one call of the loader and sets their results.
    async fn load(&self, entries: Vec<Entry<L>>) {
        let call = CallId::new();
        for entry in &entries {
            let _ = entry.result.call.set(call);
        }
        let unset = |entry: &Entry<L>| Unset { key: entry.key.clone(), result: entry.result.clone() };
        let results = entries.iter().map(unset).collect();
        let mut loading = Loading { inner: self, results };
        let batch = entries.into_iter().map(|entry| (entry.key, entry.context)).collect();
        // The inner block also covers a loader that panics before it returns its future.
        match result_of_module_call_async(async { self.loader.load_batch(batch, call).await }).await {
            Ok(values) => {
                for (index, Unset { key, result }) in std::mem::take(&mut loading.results).into_iter().enumerate() {
                    // Usually they are in the same order.
                    let value = values.get_index(index).filter(|(other, _)| **other == key).map(|(_, value)| value);
                    let _ = result.value.set(Some(Ok(value.or_else(|| values.get(&key)).cloned())));
                }
            }
            Err(failure) => loading.fail(&failure),
        }
    }
}

/// The results that a load has to set. If it is dropped before that, those who share them load again.
struct Loading<'a, L: BatchLoader> {
    inner: &'a Inner<L>,
    results: Vec<Unset<L>>,
}
/// A result that is not set yet.
struct Unset<L: BatchLoader> {
    key: L::Key,
    result: Arc<LoadResult<L::Value>>,
}
impl<L: BatchLoader> Loading<'_, L> {
    /// Fails all results.
    fn fail(mut self, failure: &Error) {
        self.finish(|| Some(Err(failure.clone())));
    }
    /// Sets all results. They leave the cache first, so that a caller that continues can retry.
    fn finish(&mut self, outcome: impl Fn() -> Option<Result<Option<L::Value>, Error>>) {
        let results = std::mem::take(&mut self.results);
        self.inner.evict(&results);
        for Unset { result, .. } in results {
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
