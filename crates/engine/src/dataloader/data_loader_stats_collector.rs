//! Statistics of data loaders: how many keys they load, and how long batches wait and take.
// Ported from core/shared/dataloader/src/main/kotlin/viaduct/dataloader/DataLoaderStatsCollector.kt
use std::fmt::Debug;

use crate::dataloader::data_loader::DataLoaderInfo;
use crate::dataloader::next_tick_dispatcher::NextTickDispatchingContext;

/// Receives the statistics of a `DataLoader`, if its `BatchLoader` provides a collector.
pub trait DataLoaderStatsCollector: Send + Sync {
    /// The number of entries in a batch, before duplicate keys were removed.
    fn log_total_key_count(&self, loader_info: &DataLoaderInfo, key_count: usize);

    /// The distinct keys that a batch is about to load.
    fn log_default_load(
        &self,
        loader_info: &DataLoaderInfo,
        keys: &[&dyn Debug],
        dispatching_context: &NextTickDispatchingContext,
    );

    /// The keys of a load with immediate dispatch, right before it starts.
    fn log_actual_loads(
        &self,
        loader_info: &DataLoaderInfo,
        keys: &[&dyn Debug],
        dispatching_context: &NextTickDispatchingContext,
    );

    /// How long a batch waited between being scheduled and being dispatched.
    fn log_load_schedule_latency(
        &self,
        loader_info: &DataLoaderInfo,
        latency_ns: u64,
        dispatching_context: &NextTickDispatchingContext,
    );

    /// How long a load took, from being scheduled to its end. `delay_ns` is the part spent waiting for the
    /// dispatch, and zero with immediate dispatch.
    fn log_load_total_latency(
        &self,
        loader_info: &DataLoaderInfo,
        latency_ns: u64,
        delay_ns: u64,
        dispatching_context: &NextTickDispatchingContext,
    );
}
