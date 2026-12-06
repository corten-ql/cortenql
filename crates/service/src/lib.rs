//! Puts a Viaduct service together from its schema, its modules and its settings.
pub mod api;
pub mod builder;
pub mod document_provider;
pub mod engine_registry;
mod execution_result;
pub mod graphiql_html;
pub mod schema_configuration;
pub mod schema_registry;
pub mod standard_viaduct;

#[cfg(test)]
mod tests;
