//! Data loaders: they collect the loads of one tick into a batch, and cache results by key.
//!
//! `data_loader` is what the rest of the engine uses, in `runtime::resolvers::loaders`: a `BatchLoader`
//! says how to load keys, and `DataLoader` adds caching and batching. `thread_safe_internal_data_loader`
//! has the cache, and `internal_dispatch_strategy` decides when a batch is loaded.
//! `next_tick_dispatcher` tells when every task of a request is suspended. That moment is a tick, and
//! it is when batches are dispatched.
#[cfg(test)]
pub mod chained_data_loader_instrumentation;
pub mod data_loader;
pub mod data_loader_instrumentation;
pub mod data_loader_stats_collector;
pub mod internal_data_loader;
pub mod internal_dispatch_strategy;
pub mod next_tick_batch_queue;
pub mod next_tick_debug;
pub mod next_tick_dispatcher;
pub mod thread_safe_internal_data_loader;

#[cfg(test)]
mod tests;
