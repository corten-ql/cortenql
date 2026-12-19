//! Calls resolvers and checkers, and loads their results in batches.
//!
//! Execution asks `data_fetcher::data_fetcher_for` for the fetcher of each field. It is one of:
//!
//! - `resolver_data_fetcher::ResolverDataFetcher`, if the field has a resolver. It prepares the object and
//!   query data that the resolver requires and calls its `dispatcher::FieldResolverDispatcher`.
//! - a fetcher that reads the field from the value that the parent resolver returned, or from a
//!   materialization of a selective resolver.
//! - the introspection fetcher, for `__` fields and types.
//!
//! The dispatchers of a schema are kept in a `dispatcher::DispatcherRegistry`, which also tells the planner what
//! each resolver and checker requires. The dispatchers in `loaders` do not call an executor directly: they go
//! through a data loader of the request, so calls that start in the same tick become one batch and equal calls
//! are made once.
//!
//! `access_check_runner` runs the checkers of a field and of the type it resolves to. `exception_handler`
//! turns the failure of a fetcher into the errors of the response and reports it.
pub(crate) mod access_check_runner;
pub(crate) mod data_fetcher;
pub mod dispatcher;
pub mod exception_handler;
pub(crate) mod loaders;
pub mod resolver_data_fetcher;
