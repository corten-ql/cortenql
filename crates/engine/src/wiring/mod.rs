//! Puts an engine together.
//!
//! `schema_factory` loads the full schema, and `schema_registry` has it and the schemas that clients see, as
//! `schema_configuration` says. `builtin_resolvers` adds the resolvers that every service has, and
//! `standard_engine` is the engine, configured by `engine_configuration`. `subscription` executes an operation again for
//! each event. `document_validation` parses and validates the documents of clients, and `document_cache` keeps the valid
//! ones.
pub mod builtin_resolvers;
pub(crate) mod document_cache;
pub(crate) mod document_validation;
pub mod engine_configuration;
pub mod query_limits;
pub mod schema_configuration;
pub mod schema_factory;
pub mod schema_registry;
pub mod standard_engine;
mod subscription;

#[cfg(test)]
mod tests;
