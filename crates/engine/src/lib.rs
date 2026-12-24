//! The engine of CortenQL: it plans and executes GraphQL operations against the resolvers of tenant modules.
//!
//! - [`api`] has the traits and values that the service and the tenant runtime use.
//! - [`runtime`] plans operations, executes them and calls the resolvers.
//! - [`wiring`] creates an engine from a schema, a configuration and the resolvers of the modules.
//!
//! The crate-private module `dataloader` batches the loads that the tasks of a request make at the same time.

// To see that a plan can be shared between threads, the compiler goes through more nested types than the default of 128.
#![recursion_limit = "256"]

pub mod api;
pub(crate) mod dataloader;
pub(crate) mod hashing;
pub mod runtime;
pub mod wiring;
