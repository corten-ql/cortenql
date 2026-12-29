//! Data loaders: they collect loads into batches, and cache results by key.
//!
//! `loader` is what the rest of the engine uses, in `runtime::resolvers::loaders`.
//! `request_tasks` runs the tasks of a request and tells when all of them wait. That is when batches
//! are loaded.
pub mod loader;
pub mod request_tasks;

#[cfg(test)]
mod tests;
