//! Calls resolvers and checkers, and loads their results in batches.
//!
//! Execution calls `data_fetcher::start_fetch` for each field that is not read in another way. The value comes from:
//!
//! - the resolver of the field, if it has one. `resolver_data_fetcher::fetch_from_resolver` prepares the object and
//!   query data that the resolver requires and calls its `loaders::FieldResolverDispatcher`.
//! - the value that the parent resolver returned.
//! - `introspection`, for `__` fields and types.
//!
//! The dispatchers of a schema are kept in a `dispatcher::DispatcherRegistry`, which also tells the planner what
//! each resolver and checker requires. The dispatchers in `loaders` do not call an executor directly: they go
//! through a data loader of the request, so calls that are made before all tasks of the request wait become one
//! batch, and equal calls are made once.
//!
//! `access_check_runner` runs the checkers of a field and of the type it resolves to. `error_handler`
//! turns the failure of a field into the errors of the response and reports it.
pub(crate) mod access_check_runner;
pub(crate) mod data_fetcher;
pub mod dispatcher;
pub mod error_handler;
pub(crate) mod loaders;
pub mod resolver_data_fetcher;
