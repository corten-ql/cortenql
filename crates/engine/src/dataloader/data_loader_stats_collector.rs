// Ported from core/shared/dataloader/src/main/kotlin/viaduct/dataloader/DataLoaderStatsCollector.kt
use std::fmt::Debug;

use crate::dataloader::data_loader::DataLoaderInfo;
use crate::dataloader::next_tick_dispatcher::NextTickDispatchingContext;

pub trait DataLoaderStatsCollector: Send + Sync {
    fn log_total_key_count(&self, loader_info: &DataLoaderInfo, key_count: usize);

    fn log_default_load(
        &self,
        loader_info: &DataLoaderInfo,
        keys: &[&dyn Debug],
        dispatching_context: &NextTickDispatchingContext,
    );

    fn log_actual_loads(
        &self,
        loader_info: &DataLoaderInfo,
        keys: &[&dyn Debug],
        dispatching_context: &NextTickDispatchingContext,
    );

    fn log_load_schedule_latency(
        &self,
        loader_info: &DataLoaderInfo,
        latency_ns: u64,
        dispatching_context: &NextTickDispatchingContext,
    );

    fn log_load_total_latency(
        &self,
        loader_info: &DataLoaderInfo,
        latency_ns: u64,
        delay_ns: u64,
        dispatching_context: &NextTickDispatchingContext,
    );
}
