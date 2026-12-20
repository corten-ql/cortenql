//! The engine of Cortenql: it plans and executes GraphQL operations against the resolvers of tenant modules.
//!
//! - [`api`] has the traits and values that the service and the tenant runtime use.
//! - [`runtime`] plans operations, executes them and calls the resolvers.
//! - [`wiring`] creates an engine from a schema, a configuration and the resolvers of the modules.
//!
//! The crate-private modules `dataloader` and `deferred` have the batching by tick and the results that
//! are either ready or pending, which the runtime is built on.
pub mod api;
pub(crate) mod dataloader;
pub(crate) mod deferred;
pub(crate) mod hashing;
pub(crate) mod logging;
pub mod runtime;
pub mod wiring;
