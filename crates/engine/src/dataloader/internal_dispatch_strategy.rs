//! When and how the entries of a data loader are loaded: together at the next tick, or each one
//! right away.
// Ported from core/shared/dataloader/src/main/kotlin/viaduct/dataloader/InternalDispatchStrategy.kt
//
// Upstream publishes a new batch, schedules it and then adds the entry, looping if another
// thread dispatched it in between. Adding the entry before scheduling removes that race.
use std::sync::atomic::Ordering;
use std::sync::{Arc, Mutex, MutexGuard};

use cortenql_errors::exceptions::result_of_tenant_call_suspend;
use cortenql_errors::throwable::{CancellationException, IllegalStateException, Throwable};

use crate::dataloader::data_loader_instrumentation::{BatchState, DataLoaderInstrumentation, KeyContext};
use crate::dataloader::internal_data_loader::{
    BatchLoaderEnvironment, BatchResult, DataLoaderOptions, DispatchScheduleFn, GenericBatchLoadFn, LoaderKey,
    LoaderValue, Try,
};
use crate::dataloader::next_tick_dispatcher::NextTickDispatchingContext;

/// Called with keys whose results must not stay cached.
pub type OnFailedDispatch<K> = Arc<dyn Fn(&[K], &Throwable) + Send + Sync>;

/// Decides when the entries of a loader are loaded.
pub enum InternalDispatchStrategy<K, V> {
    /// Collects entries into batches.
    Batch(BatchDispatchStrategy<K, V>),
    /// Loads each entry on its own.
    Immediate(ImmediateDispatchStrategy<K, V>),
}

impl<K: LoaderKey, V: LoaderValue> InternalDispatchStrategy<K, V> {
    /// Collects entries and loads them together when `batch_schedule_fn` says so.
    pub fn batch_dispatch_strategy(
        batch_load_fn: GenericBatchLoadFn<K, V>,
        batch_schedule_fn: DispatchScheduleFn,
        options: DataLoaderOptions,
        instrumentation: Arc<dyn DataLoaderInstrumentation>,
    ) -> Self {
        Self::Batch(BatchDispatchStrategy {
            loading: Loading { batch_load_fn, options, instrumentation },
            batch_schedule_fn,
            current_batch: Mutex::new(None),
        })
    }

    /// Loads each entry on its own right away.
    pub fn immediate_dispatch_strategy(
        batch_load_fn: GenericBatchLoadFn<K, V>,
        instrumentation: Arc<dyn DataLoaderInstrumentation>,
        options: DataLoaderOptions,
    ) -> Self {
        Self::Immediate(ImmediateDispatchStrategy(Loading { batch_load_fn, options, instrumentation }))
    }

    /// Whether a load runs inside the call that asked for it first, and is dropped along with that call.
    pub fn is_immediate(&self) -> bool {
        matches!(self, Self::Immediate(_))
    }

    /// The instrumentation that the strategy was created with.
    pub fn instrumentation(&self) -> &Arc<dyn DataLoaderInstrumentation> {
        match self {
            Self::Batch(s) => &s.loading.instrumentation,
            Self::Immediate(s) => &s.0.instrumentation,
        }
    }

    /// Arranges for `result` to be completed with the value for `key`.
    ///
    /// With batching this returns as soon as the entry is in a batch. With immediate dispatch it returns
    /// after the load. `on_failed_dispatch` gets the keys whose load failed, so that the cache can drop them.
    pub async fn schedule_result(
        &self,
        key: K,
        key_context: Option<KeyContext>,
        result: BatchResult<V>,
        on_failed_dispatch: OnFailedDispatch<K>,
    ) {
        let entry = Entry { key, key_context, result };
        match self {
            Self::Batch(s) => s.schedule_result(entry, on_failed_dispatch),
            Self::Immediate(s) => {
                let state = s.0.instrumentation.create_batch_state();
                s.0.add(&entry, &state);
                s.0.load(vec![entry], state, Default::default(), on_failed_dispatch).await;
            }
        }
    }
}

/// One load: the key, its context and the result to complete.
struct Entry<K, V> {
    key: K,
    key_context: Option<KeyContext>,
    result: BatchResult<V>,
}

/// What it takes to load a list of entries.
struct Loading<K, V> {
    batch_load_fn: GenericBatchLoadFn<K, V>,
    options: DataLoaderOptions,
    instrumentation: Arc<dyn DataLoaderInstrumentation>,
}
impl<K, V> Clone for Loading<K, V> {
    fn clone(&self) -> Self {
        Self {
            batch_load_fn: self.batch_load_fn.clone(),
            options: self.options.clone(),
            instrumentation: self.instrumentation.clone(),
        }
    }
}

/// Fails the entries that are still pending when it is dropped, so a load that is cancelled
/// does not strand the callers that share its results.
struct Entries<K: LoaderKey, V: LoaderValue> {
    entries: Vec<Entry<K, V>>,
    on_failed_dispatch: OnFailedDispatch<K>,
}
impl<K: LoaderKey, V: LoaderValue> Entries<K, V> {
    /// The keys of the entries, in order.
    fn keys(&self) -> Vec<K> {
        self.entries.iter().map(|e| e.key.clone()).collect()
    }
    /// Fails every entry that is still pending, after telling the cache to forget the keys.
    fn fail_all(&self, failure: &Throwable) {
        // Evict first, so that a caller resumed by the failure can retry.
        (self.on_failed_dispatch)(&self.keys(), failure);
        for e in &self.entries {
            e.result.result.complete_exceptionally(failure.clone());
        }
    }
}
impl<K: LoaderKey, V: LoaderValue> Drop for Entries<K, V> {
    fn drop(&mut self) {
        if self.entries.iter().any(|e| !e.result.result.is_completed()) {
            self.entries.iter().for_each(|e| e.result.was_dropped.store(true, Ordering::Release));
            self.fail_all(&CancellationException::new("The batch load was cancelled").into());
        }
    }
}

impl<K: LoaderKey, V: LoaderValue> Loading<K, V> {
    /// Tells the entry and the instrumentation which batch the entry has joined.
    fn add(&self, entry: &Entry<K, V>, state: &BatchState) {
        entry.result.batch_state.complete(state.clone());
        self.instrumentation.on_add_batch_entry(&entry.key, entry.key_context.as_ref(), state);
    }

    /// Loads the entries with one call of the batch load function and completes their results.
    /// If the call fails, or returns fewer results than keys, every entry fails.
    async fn load(
        &self,
        entries: Vec<Entry<K, V>>,
        state: BatchState,
        dispatching_context: NextTickDispatchingContext,
        on_failed_dispatch: OnFailedDispatch<K>,
    ) {
        if entries.is_empty() {
            return;
        }
        let env = BatchLoaderEnvironment {
            key_contexts: entries.iter().map(|e| (e.key.clone(), e.key_context.clone())).collect(),
            total_key_count: entries.len(),
            dispatching_context,
        };
        let batch = Entries { entries, on_failed_dispatch };
        let keys = batch.keys();
        let mut values: Result<Vec<Try<V>>, Throwable> =
            Err(IllegalStateException::new("The instrumentation did not run the batch load").into());
        let load = Box::pin(async {
            // Also covers a load function that panics before it returns its future.
            let run = async { (self.batch_load_fn)(keys, env).await };
            values = result_of_tenant_call_suspend(run).await;
        });
        self.instrumentation.instrument_batch_load(load, &state).await;
        let mut values = match values {
            Ok(values) => values.into_iter(),
            Err(e) => return batch.fail_all(&e),
        };
        for entry in &batch.entries {
            match values.next() {
                Some(Ok(value)) => {
                    entry.result.result.complete(value);
                }
                Some(Err(e)) => {
                    if !self.options.caching_exceptions_enabled {
                        (batch.on_failed_dispatch)(std::slice::from_ref(&entry.key), &e);
                    }
                    entry.result.result.complete_exceptionally(e);
                }
                // Upstream reads a missing single result as null, but fails a whole batch.
                None if batch.entries.len() == 1 => {
                    entry.result.result.complete(None);
                }
                None => {
                    let message = "The batch load function returned fewer results than keys";
                    return batch.fail_all(&IllegalStateException::new(message).into());
                }
            }
        }
    }
}

/// Collects entries into a batch and schedules the dispatch of each new batch.
pub struct BatchDispatchStrategy<K, V> {
    loading: Loading<K, V>,
    /// Called once for every new batch.
    batch_schedule_fn: DispatchScheduleFn,
    /// The batch that new entries join, unless it is full or dispatched.
    current_batch: Mutex<Option<Arc<Batch<K, V>>>>,
}

/// Entries that are waiting to be loaded together.
struct Batch<K, V> {
    /// `None` once dispatched, after which nothing can join.
    entries: Mutex<Option<Vec<Entry<K, V>>>>,
    /// What the instrumentation keeps for the batch.
    state: BatchState,
}
impl<K, V> Batch<K, V> {
    fn entries(&self) -> MutexGuard<'_, Option<Vec<Entry<K, V>>>> {
        self.entries.lock().unwrap_or_else(|e| e.into_inner())
    }
}

impl<K: LoaderKey, V: LoaderValue> BatchDispatchStrategy<K, V> {
    fn current_batch(&self) -> MutexGuard<'_, Option<Arc<Batch<K, V>>>> {
        self.current_batch.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Joins the current batch, or starts and schedules a new one if it is full or gone.
    fn schedule_result(&self, entry: Entry<K, V>, on_failed_dispatch: OnFailedDispatch<K>) {
        let batch = {
            let mut current = self.current_batch();
            if let Some(batch) = &*current {
                let mut entries = batch.entries();
                if let Some(entries) = entries.as_mut() {
                    if entries.len() < self.loading.options.max_batch_size {
                        self.loading.add(&entry, &batch.state);
                        entries.push(entry);
                        return;
                    }
                }
            }
            let state = self.loading.instrumentation.create_batch_state();
            self.loading.add(&entry, &state);
            let batch = Arc::new(Batch { entries: Mutex::new(Some(vec![entry])), state });
            *current = Some(batch.clone());
            batch
        };

        let (loading, scheduled) = (self.loading.clone(), batch.clone());
        let on_failed = on_failed_dispatch.clone();
        let dispatch = Box::new(move |context| {
            Box::pin(async move {
                let entries = scheduled.entries().take().unwrap_or_default();
                loading.load(entries, scheduled.state.clone(), context, on_failed).await;
            }) as futures_util::future::BoxFuture<'static, ()>
        });
        if let Err(e) = (self.batch_schedule_fn)(dispatch) {
            // Nothing will ever dispatch this batch. Fail it, and let nobody else join.
            self.current_batch().take_if(|current| Arc::ptr_eq(current, &batch));
            let entries = batch.entries().take().unwrap_or_default();
            Entries { entries, on_failed_dispatch }.fail_all(&e);
        }
    }
}

/// Loads each entry on its own, as soon as it is scheduled.
pub struct ImmediateDispatchStrategy<K, V>(Loading<K, V>);
