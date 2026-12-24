//! The engine that executes queries: planning, resolving fields, selective resolvers and
//! incremental delivery.
//!
//! A request passes through the submodules in this order:
//!
//! - `query_plan` turns the operation into a plan, with the required selections of resolvers as child plans.
//! - `execution` walks the plan, completes values against the schema and collects errors.
//! - `resolvers` calls the field and node resolvers of tenant modules, in batches, and runs access checks.
//! - `object_data` stores the results of one object, so that a field is resolved once.
//! - `select` holds selection sets in the form that resolvers see.
//! - `mat` lets a selective resolver run again when more of its fields are needed.
//! - `incremental` and `work_graph` deliver `@defer` groups after the initial result.
//! - `instrumentation` has the hooks around operations, fields and resolvers.
//! - `module_loading` checks resolvers and their required selections at startup.
//!
//! The small modules are shared by the others: `value` (a result that is ready, pending or failed),
//! `cell` (write-once slots that can be awaited), `constraints` (`@skip`, `@include` and type conditions),
//! `index` (a map that is cheap to merge) and `exceptions` (failures with a path, and their GraphQL errors).
pub mod cache_weight;
pub(crate) mod cell;
pub(crate) mod constraints;
pub(crate) mod exceptions;
pub(crate) mod execution;
#[cfg(test)]
pub(crate) mod field_predicate;
pub(crate) mod incremental;
pub(crate) mod index;
pub mod instrumentation;
pub mod mat;
pub mod module_loading;
pub(crate) mod object_data;
pub mod query_plan;
pub(crate) mod query_size;
pub mod resolvers;
pub mod select;
pub(crate) mod value;
pub(crate) mod work_graph;

#[cfg(test)]
mod tests;
