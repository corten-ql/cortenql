//! The cache of a data loader: equal keys share one result, also while it is still loading.
// Ported from core/shared/dataloader/src/main/kotlin/viaduct/dataloader/ThreadSafeInternalDataLoader.kt
use std::any::Any;
use std::collections::HashMap;
use std::sync::atomic::Ordering;
use std::sync::{Arc, Mutex, MutexGuard, Weak};

use cortenql_errors::throwable::Throwable;
#[cfg(test)]
use futures_util::future::try_join_all;
use indexmap::IndexMap;

use crate::dataloader::data_loader_instrumentation::KeyContext;
use crate::dataloader::internal_data_loader::{BatchResult, CacheKeys, LoaderKey, LoaderValue, Try};
use crate::dataloader::internal_dispatch_strategy::{InternalDispatchStrategy, OnFailedDispatch};

/// Loads values by key, sharing one result between equal keys. Clones share the cache.
pub struct ThreadSafeInternalDataLoader<K, V, C>(Arc<Inner<K, V, C>>);

impl<K, V, C> Clone for ThreadSafeInternalDataLoader<K, V, C> {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}

/// What the clones of a loader share.
struct Inner<K, V, C> {
    /// Loads the entries that are not in the cache.
    strategy: InternalDispatchStrategy<K, V>,
    /// How a key finds an existing result.
    cache_keys: CacheKeys<K, C>,
    /// Without caching every load gets a result of its own.
    caching_enabled: bool,
    /// Results by candidate group and cache key. There is one group without a candidate
    /// function.
    cache: Mutex<HashMap<u64, IndexMap<C, BatchResult<V>>>>,
}

impl<K: LoaderKey, V: LoaderValue, C: LoaderKey> Inner<K, V, C> {
    /// Locks the cache.
    fn cache(&self) -> MutexGuard<'_, HashMap<u64, IndexMap<C, BatchResult<V>>>> {
        self.cache.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// The candidate group of a cache key. Always 0 without a candidate function.
    fn group(&self, cache_key: &C) -> u64 {
        self.cache_keys.match_candidate.as_ref().map_or(0, |f| f(cache_key))
    }

    /// The shared result for a key, and whether it was just created.
    fn find_or_create(&self, key: &K) -> (BatchResult<V>, bool) {
        if !self.caching_enabled {
            return (BatchResult::new(), true);
        }
        let cache_key = (self.cache_keys.cache_key)(key);
        let group = self.group(&cache_key);
        let mut cache = self.cache();
        let results = cache.entry(group).or_default();
        let existing = match &self.cache_keys.matches {
            Some(matches) => results.iter().find(|(k, _)| matches(&cache_key, k)).map(|(_, result)| result),
            None => None,
        };
        if let Some(existing) = existing.or_else(|| results.get(&cache_key)) {
            return (existing.clone(), false);
        }
        let result = BatchResult::new();
        results.insert(cache_key, result.clone());
        (result, true)
    }

    /// Forgets the result for a key, so that the next load of the key starts again.
    fn clear(&self, key: &K) {
        if self.caching_enabled {
            let cache_key = (self.cache_keys.cache_key)(key);
            let group = self.group(&cache_key);
            if let Some(results) = self.cache().get_mut(&group) {
                results.shift_remove(&cache_key);
            }
        }
    }
}

impl<K: LoaderKey, V: LoaderValue, C: LoaderKey> ThreadSafeInternalDataLoader<K, V, C> {
    /// Panics if there is a candidate function without a match function.
    pub fn new(strategy: InternalDispatchStrategy<K, V>, cache_keys: CacheKeys<K, C>, caching_enabled: bool) -> Self {
        assert!(
            cache_keys.match_candidate.is_none() || cache_keys.matches.is_some(),
            "cacheKeyMatchCandidateFn requires cacheKeyMatchFn"
        );
        Self(Arc::new(Inner { strategy, cache_keys, caching_enabled, cache: Mutex::default() }))
    }

    /// Loads several keys at once, in order. Fails with the first error.
    #[cfg(test)]
    pub async fn load_many(
        &self,
        keys: Vec<K>,
        key_contexts: Vec<Option<KeyContext>>,
    ) -> Result<Vec<Option<V>>, Throwable> {
        let contexts = key_contexts.into_iter().chain(std::iter::repeat(None));
        try_join_all(keys.into_iter().zip(contexts).map(|(k, c)| self.load(k, c))).await
    }

    /// Loads one key. A key that is cached or loading shares that result. Otherwise the key goes to the
    /// dispatch strategy.
    ///
    /// The failure of a whole batch is never cached. The error of a single key is cached, unless
    /// `caching_exceptions_enabled` is off.
    ///
    /// If another caller made the load and gave up on it, this one loads the key itself.
    pub async fn load(&self, key: K, key_context: Option<KeyContext>) -> Try<V> {
        loop {
            let (result, was_dropped) = self.load_once(&key, key_context.as_ref()).await?;
            if !was_dropped || !self.0.strategy.is_immediate() {
                return result;
            }
        }
    }

    /// Loads a key, or waits for the load of another caller. Also says whether that load was dropped.
    async fn load_once(&self, key: &K, key_context: Option<&KeyContext>) -> Result<(Try<V>, bool), Throwable> {
        let inner = &self.0;
        let (entry, created) = inner.find_or_create(key);
        if created {
            let weak: Weak<Inner<K, V, C>> = Arc::downgrade(inner);
            let on_failed: OnFailedDispatch<K> = Arc::new(move |keys, _| {
                if let Some(inner) = weak.upgrade() {
                    keys.iter().for_each(|k| inner.clear(k));
                }
            });
            let (k, c) = (key.clone(), key_context.cloned());
            inner.strategy.schedule_result(k, c, entry.clone(), on_failed).await;
        }
        // Another task may have created the entry without having added it to a batch yet.
        let batch_state = entry.batch_state.deferred().await?;
        let instrumentation = inner.strategy.instrumentation();
        let on_complete = instrumentation.begin_load(key, key_context, &batch_state);
        let result = entry.result.deferred().await;
        let observed = result.as_ref().map(|v| v.as_ref().map(|v| v as &(dyn Any + Send + Sync)));
        on_complete(observed, &batch_state);
        Ok((result, entry.was_dropped.load(Ordering::Acquire)))
    }

    /// Forgets the result for a key.
    #[cfg(test)]
    pub fn clear(&self, key: &K) {
        self.0.clear(key);
    }

    /// Forgets all results.
    #[cfg(test)]
    pub fn clear_all(&self) {
        self.0.cache().clear();
    }
}
