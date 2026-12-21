//! Data loaders: they collect the loads of one tick into a batch, and cache results by key.
//!
//! `loader` is what the rest of the engine uses, in `runtime::resolvers::loaders`.
//! `next_tick_dispatcher` tells when every task of a request is suspended. That moment is a tick, and
//! it is when batches are loaded.
pub mod loader;
pub mod next_tick_dispatcher;

// The loader that `loader` replaced. Only its own tests use it, and the next step removes both.
#[cfg(test)]
pub mod data_loader;
#[cfg(test)]
pub mod internal_data_loader;
#[cfg(test)]
pub mod internal_dispatch_strategy;
#[cfg(test)]
pub mod thread_safe_internal_data_loader;

#[cfg(test)]
mod tests;
