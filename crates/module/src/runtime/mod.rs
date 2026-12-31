//! Makes the resolvers of modules available to the engine.
//!
//! The main entry points:
//!
//! - [`resolver`]: the `#[resolver]` attribute, which makes an async function a resolver and registers it.
//! - [`resolvers!`]: makes a [`resolvers::Resolvers`] of every registered resolver in the Rust module
//!   it is called in and in the Rust modules below it.
//! - [`registration::Services`]: what the resolvers of a module share, such as a database. A resolver takes
//!   them as parameters.
//! - [`provide`]: the `#[provide]` attribute, which makes a service that the module has itself.
//! - [`fragment`]: the `#[fragment]` attribute, which makes the fragments in a constant known to the module.
//! - [`access_check`]: the `#[access_check]` attribute, which makes an async function decide who may use a field or a type
//!   of the module.
//! - [`access_checks::AccessChecks`]: who may use which field, for rules of the whole app.
//! - [`resolvers::load_modules`]: turns modules into what the builder of a service takes.
//!
//! ```no_run
//! # include!(concat!(env!("CARGO_MANIFEST_DIR"), "/testdata/examples.rs"));
//! pub fn module(database: Arc<Database>) -> Result<Resolvers> {
//!     resolvers!("users", Services::default().with(database))
//! }
//!
//! async fn create(schema: SchemaConfiguration, database: Arc<Database>) -> Result<CortenQL> {
//!     let builder = CortenQL::builder().with_schema_configuration(schema);
//!     builder.with_modules(load_modules([module(database)?])?).build().await
//! }
//! # fn main() {}
//! ```
//!
//! The private modules hold the adapters between the resolver traits of [`api`](crate::api) and the executors
//! that the engine calls.
pub use crate::{__cortenql_code_location, __cortenql_collected_place, resolvers};

pub mod access_checks;
mod field_executor;
mod module_access_check;
mod node_executor;
pub mod registration;
pub mod resolvers;
mod variables_provider_executor;

pub use cortenql_macros::{access_check, fragment, provide, resolver};

#[cfg(test)]
mod tests;
