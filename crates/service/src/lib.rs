//! Puts a CortenQL service together from its schema, its modules and its settings, and executes operations.
//!
//! The main entry points:
//!
//! - [`cortenql::CortenQL`]: the service. [`CortenQL::builder`] starts a
//!   [`builder::CortenQLBuilder`], and `build()` loads and validates the schema and the resolvers. `execute` gives a
//!   complete result, or if the input allows it one whose parts arrive later (`@defer`). `reactive_execute` gives
//!   such parts as a stream from the start.
//! - [`schema_configuration::SchemaConfiguration`] and [`schema_configuration::ScopeConfig`]: where the schema
//!   comes from, and which schemas clients can use.
//! - [`api::execution_result`]: the results, with `to_specification()` for the response as JSON.
//! - [`graphiql_html`]: the GraphiQL IDE as a page to serve.
//!
//! ```
//! # use cortenql::prelude::*;
//! # mod schema {
//! #     cortenql::schema!("../cortenql/schema/greetings.graphqls");
//! # }
//! # #[resolver]
//! # async fn greeting(_: FieldContext<schema::query::Greeting>) -> FieldResult<schema::query::Greeting> {
//! #     Ok("Hello, World!".into())
//! # }
//! # #[tokio::main(flavor = "current_thread")]
//! # async fn main() -> Result<()> {
//! let schema = SchemaConfiguration::from_sdl("extend type Query { greeting: String! @resolver }");
//! let builder = CortenQL::builder().with_schema_configuration(schema);
//! let cortenql = builder.with_modules(load_modules([resolvers!("greetings")?])?).build().await?;
//!
//! let result = cortenql.execute(ExecutionInput::new("{ greeting }"), &SchemaId::Base).await?;
//! let response = serde_json::to_string(&result.to_specification()).unwrap();
//! assert_eq!(r#"{"data":{"greeting":"Hello, World!"}}"#, response);
//! # Ok(())
//! # }
//! ```
//!
//! [`CortenQL::builder`]: cortenql::CortenQL::builder
mod access_checks;
pub mod api;
pub mod builder;
pub mod cortenql;
pub mod document_provider;
pub mod engine_registry;
mod execution_result;
pub mod graphiql_html;
pub mod schema_configuration;
pub mod schema_registry;

#[cfg(test)]
mod tests;
