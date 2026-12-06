// Ported from core/shared/dataloader/src/main/kotlin/viaduct/dataloader/DataLoaderStatsCollector.kt
use std::fmt::Debug;

use crate::dataloader::data_loader::DataLoaderInfo;
use crate::dataloader::next_tick_dispatcher::NextTickDispatchingContext;

/// Named values that an instrumentation reports at the end of a request.
pub trait InstrumentationDebug {
    fn to_map(&self) -> Vec<(String, String)>;
}
pub type InstrumentationDebugFn = Box<dyn Fn() -> Option<Box<dyn InstrumentationDebug>> + Send + Sync>;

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

    /// Lets an instrumentation contribute to the log at the end of a request.
    fn register_instrumentation_debug(
        &self,
        debug_name: &str,
        loader_info: &DataLoaderInfo,
        instrumentation_debug_fn: InstrumentationDebugFn,
    );
}
