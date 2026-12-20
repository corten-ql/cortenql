//! A model of GraphQL schemas, and the rules that CortenQL checks them with.
pub mod cortenql_reverse_schema;
pub mod cortenql_schema;
pub mod invariants;
pub mod literal;
mod resource_paths;
pub mod schema_definition_reconciler;
pub mod schema_filter;
pub mod schema_provenance;
pub mod to_document;
pub mod type_definition_registry_decoder;
pub mod validation;

#[cfg(test)]
mod tests;
