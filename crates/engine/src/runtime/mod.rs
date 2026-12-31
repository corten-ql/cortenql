//! The engine that executes queries: planning, resolving fields, selective resolvers and
//! incremental delivery.
//!
//! A request passes through the submodules in this order:
//!
//! - `execution` finds out what is needed of each object, resolves it, completes values against the schema and collects
//!   errors.
//! - `resolvers` calls the field and node resolvers of modules, in batches.
//! - `select` holds selection sets in the form that resolvers see.
//! - `incremental` and `work_graph` deliver `@defer` groups after the initial result.
//! - `instrumentation` has the hooks around operations, fields and resolvers.
//! - `module_loading` checks resolvers and their required selections at startup.
//!
//! The small modules are shared by the others: `value` (a result that is ready, pending or failed),
//! `constraints` (`@skip`, `@include` and type conditions) and `errors` (failures with a path, and their GraphQL errors).
pub(crate) mod argument_size;
pub(crate) mod cache_weight;
pub(crate) mod constraints;
pub(crate) mod errors;
pub(crate) mod execution;
pub(crate) mod incremental;
pub mod instrumentation;
pub mod module_loading;
pub mod resolvers;
pub mod select;
pub(crate) mod value;
pub(crate) mod work_graph;

#[cfg(test)]
mod tests;
