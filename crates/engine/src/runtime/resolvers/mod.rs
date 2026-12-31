//! Calls resolvers, and loads their results in batches.
//!
//! The dispatchers of a schema are kept in a `dispatcher::DispatcherRegistry`, which also knows what each resolver and
//! checker requires. The dispatchers in `loaders` do not call an executor directly: they go through a data loader of the
//! request, so calls that are made before all tasks of the request wait become one batch, and equal calls are made once.
//!
//! `error_handler` turns the failure of a field into the errors of the response and reports it.
pub mod dispatcher;
pub mod error_handler;
pub(crate) mod loaders;
