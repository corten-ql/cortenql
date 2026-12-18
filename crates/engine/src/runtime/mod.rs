//! The engine that executes queries: planning, resolving fields, selective resolvers and
//! incremental delivery.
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
pub(crate) mod object_data;
pub mod query_plan;
pub mod resolvers;
pub mod select;
pub mod tenant_loading;
pub(crate) mod value;
pub(crate) mod work_graph;

#[cfg(test)]
mod tests;
