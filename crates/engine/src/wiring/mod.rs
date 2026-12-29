//! Puts an engine together.
//!
//! `schema_factory` loads the schema, `builtin_resolvers` adds the resolvers that every service has, and
//! `engine_factory` creates an engine (`standard_engine`) for each schema that clients see, configured by
//! `engine_configuration`. `subscription` executes an operation again for each event. `document_validation` parses and
//! validates the documents of clients, and `document_cache` keeps the valid ones.
pub mod builtin_resolvers;
pub(crate) mod document_cache;
pub(crate) mod document_validation;
pub mod engine_configuration;
pub mod engine_factory;
pub mod query_limits;
pub mod schema_factory;
pub(crate) mod standard_engine;
mod subscription;

#[cfg(test)]
mod tests;
