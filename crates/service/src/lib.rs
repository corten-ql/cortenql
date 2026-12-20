//! Puts a Cortenql service together from its schema, its modules and its settings, and executes operations.
//!
//! The main entry points:
//!
//! - [`standard_viaduct::StandardViaduct`]: the service. [`StandardViaduct::builder`] starts a
//!   [`builder::Builder`], and `build()` loads and validates the schema and the resolvers.
//! - [`api::viaduct::Viaduct`]: the trait with `execute`, for a complete result, and `reactive_execute`, for
//!   results that arrive in parts (`@defer`). Import it to call them on a `StandardViaduct`.
//! - [`schema_configuration::SchemaConfiguration`] and [`schema_configuration::ScopeConfig`]: where the schema
//!   comes from, and which schemas clients can use.
//! - [`api::execution_result`]: the results, with `to_specification()` for the response as JSON.
//! - [`graphiql_html`]: the GraphiQL IDE as a page to serve.
//!
//! ```ignore
//! let schema = SchemaConfiguration::from_sdl(include_str!("../schema.graphqls"));
//! let builder = StandardViaduct::builder().with_schema_configuration(schema);
//! let cortenql = builder.with_modules(load_modules([resolvers::module()?])?).build().await?;
//!
//! let result = cortenql.execute(ExecutionInput::new("{ greeting }"), &SchemaId::Base).await?;
//! println!("{:?}", result.to_specification());
//! ```
//!
//! [`StandardViaduct::builder`]: standard_viaduct::StandardViaduct::builder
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
