// Ported from core/shared/dataloader/src/main/kotlin/viaduct/dataloader/ThreadSafeInternalDataLoader.kt
use std::any::Any;
use std::collections::HashMap;
use std::sync::{Arc, Mutex, MutexGuard, Weak};

#[cfg(test)]
use futures_util::future::try_join_all;
use indexmap::IndexMap;
#[cfg(test)]
use viaduct_errors::throwable::Throwable;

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

struct Inner<K, V, C> {
    strategy: InternalDispatchStrategy<K, V>,
    cache_keys: CacheKeys<K, C>,
    caching_enabled: bool,
    /// Results by candidate group and cache key. There is one group without a candidate
    /// function.
    cache: Mutex<HashMap<u64, IndexMap<C, BatchResult<V>>>>,
}

impl<K: LoaderKey, V: LoaderValue, C: LoaderKey> Inner<K, V, C> {
    fn cache(&self) -> MutexGuard<'_, HashMap<u64, IndexMap<C, BatchResult<V>>>> {
        self.cache.lock().unwrap_or_else(|e| e.into_inner())
    }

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
            Some(matches) => {
                results.iter().find(|(k, _)| matches(&cache_key, k)).map(|(_, result)| result)
            }
            None => None,
        };
        if let Some(existing) = existing.or_else(|| results.get(&cache_key)) {
            return (existing.clone(), false);
        }
        let result = BatchResult::new();
        results.insert(cache_key, result.clone());
        (result, true)
    }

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
    pub fn new(
        strategy: InternalDispatchStrategy<K, V>,
        cache_keys: CacheKeys<K, C>,
        caching_enabled: bool,
    ) -> Self {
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

    pub async fn load(&self, key: K, key_context: Option<KeyContext>) -> Try<V> {
        let inner = &self.0;
        let (entry, created) = inner.find_or_create(&key);
        if created {
            let weak: Weak<Inner<K, V, C>> = Arc::downgrade(inner);
            let on_failed: OnFailedDispatch<K> = Arc::new(move |keys, _| {
                if let Some(inner) = weak.upgrade() {
                    keys.iter().for_each(|k| inner.clear(k));
                }
            });
            let (k, c) = (key.clone(), key_context.clone());
            inner.strategy.schedule_result(k, c, entry.clone(), on_failed).await;
        }
        // Another task may have created the entry without having added it to a batch yet.
        let batch_state = entry.batch_state.deferred().await?;
        let instrumentation = inner.strategy.instrumentation();
        let on_complete = instrumentation.begin_load(&key, key_context.as_ref(), &batch_state);
        let result = entry.result.deferred().await;
        let observed = result.as_ref().map(|v| v.as_ref().map(|v| v as &(dyn Any + Send + Sync)));
        on_complete(observed, &batch_state);
        result
    }

    #[cfg(test)]
    pub fn clear(&self, key: &K) {
        self.0.clear(key);
    }

    #[cfg(test)]
    pub fn clear_all(&self) {
        self.0.cache().clear();
    }
}
