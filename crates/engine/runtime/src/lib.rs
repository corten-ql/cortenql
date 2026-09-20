//! The engine that executes queries.
//!
//! This is being ported from the bottom up. The other files in this folder are drafts that are not
//! compiled yet: results and their storage, query plans, execution, loading of tenant code,
//! validation, instrumentation and incremental delivery.
pub mod cell;
pub mod constraints;
pub mod select;
pub mod value;

#[cfg(test)]
mod tests;
