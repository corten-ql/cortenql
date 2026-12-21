//! Data loaders: they collect the loads of one tick into a batch, and cache results by key.
//!
//! `loader` is what the rest of the engine uses, in `runtime::resolvers::loaders`.
//! `next_tick_dispatcher` tells when every task of a request is suspended. That moment is a tick, and
//! it is when batches are loaded.
pub mod loader;
pub mod next_tick_dispatcher;

#[cfg(test)]
mod tests;
