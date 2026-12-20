//! The data loader that the engine uses: a [`BatchLoader`] with caching and batching around it.
// Ported from core/shared/dataloader/src/main/kotlin/viaduct/dataloader/DataLoader.kt
//
// Upstream is an abstract class whose open members configure it. Here a type implements
// `BatchLoader`, and `DataLoader` adds caching and batching to it.
use std::collections::HashMap;
use std::fmt::Debug;
use std::sync::Arc;
use std::time::Instant;

use cortenql_errors::throwable::Throwable;
use futures_util::future::BoxFuture;

use crate::dataloader::data_loader_instrumentation::{DataLoaderInstrumentation, DefaultInstrumentation, KeyContext};
use crate::dataloader::data_loader_stats_collector::DataLoaderStatsCollector;
use crate::dataloader::internal_data_loader::{
    next_tick_schedule_fn, BatchLoaderEnvironment, CacheKeys, DataLoaderOptions, DispatchScheduleFn,
    GenericBatchLoadFn, InternalDataLoader, LoaderKey, LoaderValue, Try,
};
use crate::dataloader::internal_dispatch_strategy::InternalDispatchStrategy;

/// Names a loader in statistics.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DataLoaderInfo {
    /// The name of the type without its path.
    pub loader_name: String,
    /// The full name of the type.
    pub loader_class: String,
}

/// The future of a batch load: results by key, or the failure of the whole load.
pub type LoadResult<'a, K, V> = BoxFuture<'a, Result<HashMap<K, Try<V>>, Throwable>>;

/// Loads the values for a batch of keys. The other methods configure the [`DataLoader`] around it.
pub trait BatchLoader: Send + Sync + 'static {
    /// What callers load by.
    type Key: LoaderKey;
    /// What a load gives.
    type Value: LoaderValue;
    /// Usually the same as `Key`.
    type CacheKey: LoaderKey;

    /// Loads distinct keys. Keys missing from the map have no value. An error in the map
    /// applies to its key, and a failure of the whole call applies to every key.
    fn internal_load<'a>(
        &'a self,
        keys: Vec<Self::Key>,
        environment: BatchLoaderEnvironment<Self::Key>,
    ) -> LoadResult<'a, Self::Key, Self::Value>;

    /// How a load finds an existing result. Usually `CacheKeys::identity()`.
    fn cache_keys(&self) -> CacheKeys<Self::Key, Self::CacheKey>;

    /// The name of the loader for statistics. By default, the name of its type.
    fn loader_info(&self) -> DataLoaderInfo {
        let loader_class = std::any::type_name::<Self>().to_owned();
        let loader_name = loader_class.rsplit("::").next().unwrap_or_default().to_owned();
        DataLoaderInfo { loader_name, loader_class }
    }
    /// Observes loads and batches. The default does nothing.
    fn instrumentation(&self) -> Arc<dyn DataLoaderInstrumentation> {
        Arc::new(DefaultInstrumentation)
    }
    /// The size of a batch and what is cached.
    fn data_loader_options(&self) -> DataLoaderOptions {
        DataLoaderOptions::default()
    }
    /// Whether to load each key on its own right away, which leaves only the caching.
    fn should_use_immediate_dispatch(&self) -> bool {
        false
    }
    /// Receives counts and latencies. `None` by default.
    fn stats_collector(&self) -> Option<Arc<dyn DataLoaderStatsCollector>> {
        None
    }
    /// Decides when a batch is dispatched. By default, at the next tick of the running `NextTickDispatcher`.
    fn batch_schedule_fn(&self) -> DispatchScheduleFn {
        next_tick_schedule_fn()
    }
}

/// A [`BatchLoader`] with caching and batching.
pub struct DataLoader<L: BatchLoader> {
    #[cfg(test)]
    loader: Arc<L>,
    internal: InternalDataLoader<L::Key, L::Value, L::CacheKey>,
}

/// The time since `since`, in nanoseconds.
fn nanos(since: Instant) -> u64 {
    since.elapsed().as_nanos() as u64
}
/// The keys as values that can be printed.
fn as_debug<K: Debug>(keys: &[K]) -> Vec<&dyn Debug> {
    keys.iter().map(|k| k as &dyn Debug).collect()
}

impl<L: BatchLoader> DataLoader<L> {
    /// Reads the configuration from the loader once.
    pub fn new(loader: L) -> Self {
        let loader = Arc::new(loader);
        let (options, stats) = (loader.data_loader_options(), loader.stats_collector());
        let info = Arc::new(loader.loader_info());
        let caching_enabled = options.caching_enabled;
        let load = Self::load_fn(loader.clone(), stats.clone(), info.clone());
        let strategy = if loader.should_use_immediate_dispatch() {
            let load = Self::timed(load, stats, info);
            InternalDispatchStrategy::immediate_dispatch_strategy(load, loader.instrumentation(), options)
        } else {
            let schedule = Self::timed_schedule(loader.batch_schedule_fn(), stats, info);
            InternalDispatchStrategy::batch_dispatch_strategy(load, schedule, options, loader.instrumentation())
        };
        let internal = InternalDataLoader::new(strategy, loader.cache_keys(), caching_enabled);
        Self {
            #[cfg(test)]
            loader,
            internal,
        }
    }

    /// The loader itself.
    #[cfg(test)]
    pub fn loader(&self) -> &L {
        &self.loader
    }

    /// Loads one key. Loads that are made in the same tick go into one batch. With caching, a key that was
    /// loaded before, or is loading, shares that result.
    pub async fn load(&self, key: L::Key, key_context: Option<KeyContext>) -> Try<L::Value> {
        self.internal.load(key, key_context).await
    }
    /// Loads several keys at once, in order. Fails with the first error.
    #[cfg(test)]
    pub async fn load_many(
        &self,
        keys: Vec<L::Key>,
        key_contexts: Vec<Option<KeyContext>>,
    ) -> Result<Vec<Option<L::Value>>, Throwable> {
        self.internal.load_many(keys, key_contexts).await
    }

    /// Adapts the loader to the dispatch strategy: removes duplicate keys, reports to the stats collector, and
    /// returns the results in the order of the keys. A key that the loader did not return has no value.
    fn load_fn(
        loader: Arc<L>,
        stats: Option<Arc<dyn DataLoaderStatsCollector>>,
        info: Arc<DataLoaderInfo>,
    ) -> GenericBatchLoadFn<L::Key, L::Value> {
        Arc::new(move |keys, env| {
            let (loader, stats, info) = (loader.clone(), stats.clone(), info.clone());
            Box::pin(async move {
                let distinct: indexmap::IndexSet<L::Key> = keys.iter().cloned().collect();
                let distinct: Vec<L::Key> = distinct.into_iter().collect();
                if let Some(stats) = &stats {
                    stats.log_default_load(&info, &as_debug(&distinct), &env.dispatching_context);
                    stats.log_total_key_count(&info, env.total_key_count);
                }
                Ok(match loader.internal_load(distinct, env).await {
                    Ok(results) => keys.iter().map(|k| results.get(k).cloned().unwrap_or(Ok(None))).collect(),
                    Err(e) => vec![Err(e); keys.len()],
                })
            })
        })
    }

    /// Reports every load and how long it took to the stats collector. Used with immediate dispatch.
    fn timed(
        load: GenericBatchLoadFn<L::Key, L::Value>,
        stats: Option<Arc<dyn DataLoaderStatsCollector>>,
        info: Arc<DataLoaderInfo>,
    ) -> GenericBatchLoadFn<L::Key, L::Value> {
        let Some(stats) = stats else { return load };
        Arc::new(move |keys, env| {
            let (stats, info, start) = (stats.clone(), info.clone(), Instant::now());
            let context = env.dispatching_context.clone();
            stats.log_actual_loads(&info, &as_debug(&keys), &context);
            let loading = load(keys, env);
            Box::pin(async move {
                let result = loading.await;
                stats.log_load_total_latency(&info, nanos(start), 0, &context);
                result
            })
        })
    }

    /// Reports to the stats collector how long a batch waited for its dispatch, and how long it took in all.
    fn timed_schedule(
        schedule: DispatchScheduleFn,
        stats: Option<Arc<dyn DataLoaderStatsCollector>>,
        info: Arc<DataLoaderInfo>,
    ) -> DispatchScheduleFn {
        let Some(stats) = stats else { return schedule };
        Arc::new(move |dispatch| {
            let (stats, info, start) = (stats.clone(), info.clone(), Instant::now());
            schedule(Box::new(move |context| {
                Box::pin(async move {
                    let delay = nanos(start);
                    stats.log_load_schedule_latency(&info, delay, &context);
                    dispatch(context.clone()).await;
                    stats.log_load_total_latency(&info, nanos(start), delay, &context);
                })
            }))
        })
    }
}
