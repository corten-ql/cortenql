//! Small examples of everything that is needed to write a service. `build.rs` generates the types
//! for the schemas in `schemas`.
//!
//! - [`users`]: resolvers for fields and nodes, and mutations
//! - [`batching`]: resolvers that get several objects or nodes at once
//! - [`scopes`]: different schemas for different clients
//! - [`variables`]: variables in the selections that a resolver requires
pub mod batching;
pub mod scopes;
pub mod users;
pub mod variables;

use vd_service_runtime::schema_configuration::SchemaConfiguration;
use vd_service_runtime::standard_viaduct::StandardViaduct;
use vd_tenant_api::Result;
use vd_tenant_runtime::tenant_module::{load_modules, TenantModule};

/// Starts a service. Fails if the schema is invalid, or if a resolver is missing.
pub async fn start(schema: SchemaConfiguration, modules: Vec<TenantModule>) -> Result<StandardViaduct> {
    let (configs, code) = load_modules(modules)?;
    let builder = StandardViaduct::builder().with_schema_configuration(schema);
    builder.with_code(code).with_module_config_sources(configs).build().await
}

#[cfg(test)]
mod tests;
