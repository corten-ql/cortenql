//! The parts that a data loader is made of: keys, values, options, and the functions that load and
//! schedule batches.
// Ported from core/shared/dataloader/src/main/kotlin/viaduct/dataloader/InternalDataLoader.kt
use std::collections::HashMap;
use std::fmt::Debug;
use std::hash::Hash;
use std::sync::atomic::AtomicBool;
use std::sync::Arc;

use cortenql_errors::throwable::Throwable;
use futures_util::future::BoxFuture;

use crate::dataloader::data_loader_instrumentation::{BatchState, KeyContext};
use crate::dataloader::next_tick_dispatcher::{next_tick, NextTickDispatchingContext};
pub use crate::dataloader::thread_safe_internal_data_loader::ThreadSafeInternalDataLoader as InternalDataLoader;
use crate::deferred::deferred::CompletableDeferred;

/// What can be the key of a loader.
pub trait LoaderKey: Clone + Eq + Hash + Debug + Send + Sync + 'static {}
impl<K: Clone + Eq + Hash + Debug + Send + Sync + 'static> LoaderKey for K {}
/// Values are shared by all loads of a key, so they should be cheap to clone.
pub trait LoaderValue: Clone + Send + Sync + 'static {}
impl<V: Clone + Send + Sync + 'static> LoaderValue for V {}

/// The result for one key: a value, no value, or an error.
pub type Try<V> = Result<Option<V>, Throwable>;

/// Loads the values for distinct keys, in the order of the keys.
pub type GenericBatchLoadFn<K, V> =
    Arc<dyn Fn(Vec<K>, BatchLoaderEnvironment<K>) -> BoxFuture<'static, Result<Vec<Try<V>>, Throwable>> + Send + Sync>;

/// What a batch load function gets besides the keys.
#[derive(Clone)]
pub struct BatchLoaderEnvironment<K> {
    /// The context that the caller attached to each key.
    pub key_contexts: HashMap<K, Option<KeyContext>>,
    /// The number of entries in the batch, before duplicate keys were removed.
    pub total_key_count: usize,
    /// The tick in which the batch was dispatched.
    pub dispatching_context: NextTickDispatchingContext,
}

/// How a loader batches and caches.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DataLoaderOptions {
    /// A batch of this size is full, and the next load starts a new one.
    pub max_batch_size: usize,
    /// Whether an error for a key is cached like a value. Disable it for transient errors.
    pub caching_exceptions_enabled: bool,
    /// Whether completed and in-flight results are reused.
    pub caching_enabled: bool,
}
impl Default for DataLoaderOptions {
    fn default() -> Self {
        Self { max_batch_size: 1000, caching_exceptions_enabled: true, caching_enabled: true }
    }
}

/// The pending result of one entry, along with the state of the batch it joined.
pub struct BatchResult<V> {
    /// The value for the key.
    pub result: CompletableDeferred<Option<V>>,
    /// Set when the entry is added to a batch.
    pub batch_state: CompletableDeferred<BatchState>,
    /// Whether the load was dropped before it had a result. Set before `result` is completed.
    pub was_dropped: Arc<AtomicBool>,
}
impl<V> Clone for BatchResult<V> {
    fn clone(&self) -> Self {
        Self {
            result: self.result.clone(),
            batch_state: self.batch_state.clone(),
            was_dropped: self.was_dropped.clone(),
        }
    }
}
impl<V: LoaderValue> BatchResult<V> {
    /// A result that is pending and not in a batch yet.
    pub fn new() -> Self {
        Self {
            result: CompletableDeferred::new(None),
            batch_state: CompletableDeferred::new(None),
            was_dropped: Arc::default(),
        }
    }
}
impl<V: LoaderValue> Default for BatchResult<V> {
    fn default() -> Self {
        Self::new()
    }
}

/// Dispatches one batch.
pub type DispatchFn = Box<dyn FnOnce(NextTickDispatchingContext) -> BoxFuture<'static, ()> + Send>;
/// Arranges for a batch to be dispatched later. Fails if that is not possible.
pub type DispatchScheduleFn = Arc<dyn Fn(DispatchFn) -> Result<(), Throwable> + Send + Sync>;

/// Dispatches when every task of the running [`crate::dataloader::next_tick_dispatcher::NextTickDispatcher`]
/// is suspended. Kotlin: `NextTickScheduleFn`.
pub fn next_tick_schedule_fn() -> DispatchScheduleFn {
    Arc::new(next_tick)
}

/// How a loader finds an existing result for a key.
pub struct CacheKeys<K, C> {
    /// The cache key of a key.
    pub cache_key: Arc<dyn Fn(&K) -> C + Send + Sync>,
    /// Whether a new cache key (first) can use the result of an existing one (second).
    /// Runs while the cache is locked, so it must not use the loader.
    pub matches: Option<Arc<dyn Fn(&C, &C) -> bool + Send + Sync>>,
    /// Narrows `matches` to keys in the same group. Keys that can match must be in the same
    /// group. Merging unrelated groups is only slower, so a hash is a good choice.
    pub match_candidate: Option<Arc<dyn Fn(&C) -> u64 + Send + Sync>>,
}
impl<K: LoaderKey> CacheKeys<K, K> {
    /// Each key is its own cache key.
    pub fn identity() -> Self {
        Self { cache_key: Arc::new(K::clone), matches: None, match_candidate: None }
    }
}

/// A batch load function that returns values by key.
#[cfg(test)]
pub type MappedBatchLoadFn<K, V> = Arc<
    dyn Fn(Vec<K>, BatchLoaderEnvironment<K>) -> BoxFuture<'static, Result<HashMap<K, Option<V>>, Throwable>>
        + Send
        + Sync,
>;

/// Adapts a function that returns a map. Keys missing from it have no value, and a failure
/// applies to every key.
#[cfg(test)]
pub(crate) fn generic_batch_load_fn<K: LoaderKey, V: LoaderValue>(
    load: MappedBatchLoadFn<K, V>,
) -> GenericBatchLoadFn<K, V> {
    Arc::new(move |keys, env| {
        let loading = load(keys.clone(), env);
        Box::pin(async move {
            Ok(match loading.await {
                Ok(values) => keys.iter().map(|k| Ok(values.get(k).cloned().flatten())).collect(),
                Err(e) => vec![Err(e); keys.len()],
            })
        })
    })
}
