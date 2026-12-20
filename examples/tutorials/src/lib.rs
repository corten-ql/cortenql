//! Small examples of everything that is needed to write a service. `build.rs` generates the types
//! for the schemas in `schemas`.
//!
//! - [`users`]: resolvers for fields and nodes, and mutations
//! - [`batching`]: resolvers that get several objects or nodes at once
//! - [`scopes`]: different schemas for different clients
//! - [`variables`]: variables in the selections that a resolver requires
use cortenql::prelude::*;

pub mod batching;
pub mod scopes;
pub mod users;
pub mod variables;

/// Starts a service. Fails if the schema is invalid, or if a resolver is missing.
pub async fn start(schema: SchemaConfiguration, modules: Vec<TenantModule>) -> Result<CortenQL> {
    let builder = CortenQL::builder().with_schema_configuration(schema);
    builder.with_modules(load_modules(modules)?).build().await
}

#[cfg(test)]
mod tests;
