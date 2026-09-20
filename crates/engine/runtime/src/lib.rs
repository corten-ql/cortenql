//! The engine that executes queries.
//!
//! This is being ported from the bottom up. The other files in this folder are drafts that are not
//! compiled yet: execution, loading of tenant code, validation, instrumentation and incremental
//! delivery.
pub mod cell;
pub mod composite_local_context;
pub mod constraints;
pub mod dispatcher;
pub mod field_predicate;
pub mod field_resolution_result;
pub mod index;
pub mod mat;
pub mod object_engine_result;
pub mod query_plan;
pub mod select;
pub mod value;

#[cfg(test)]
mod tests;
