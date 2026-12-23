//! Makes the resolvers of tenants available to the engine.
//!
//! The main entry points:
//!
//! - [`resolver`]: the `#[resolver]` attribute, which registers the `impl` of a resolver trait.
//! - [`tenant_module!`]: makes a [`tenant_module::TenantModule`] of every registered resolver in the Rust module
//!   it is called in and in the modules below it.
//! - [`registration::Services`]: what the resolvers of a module share, such as a database. [`inject`] names
//!   the fields of a resolver that are filled from it.
//! - [`provide`]: the `#[provide]` attribute, which makes a service that the module has itself.
//! - [`fragment`]: the `#[fragment]` attribute, which makes the fragments in a constant known to the module.
//! - [`access_checks::AccessChecks`]: who may use which field.
//! - [`tenant_module::load_modules`]: turns modules into what the builder of a service takes.
//!
//! ```ignore
//! pub fn module(database: Arc<Database>) -> Result<TenantModule> {
//!     tenant_module!("users", Services::default().with(database))
//! }
//!
//! let builder = CortenQL::builder().with_schema_configuration(schema);
//! let cortenql = builder.with_modules(load_modules([module(database)?])?).build().await?;
//! ```
//!
//! The private modules hold the adapters between the resolver traits of the tenant API and the executors
//! that the engine calls.
/// `#[resolver]` refers to this crate as `cortenql::tenant_runtime`, and to the tenant API next to it.
#[cfg(test)]
extern crate self as cortenql;
#[cfg(test)]
use cortenql_tenant_api as tenant_api;
#[cfg(test)]
mod tenant_runtime {
    pub use crate::__cortenql_registration_path;
    pub use crate::registration;
}

pub mod access_checks;
mod field_executor;
mod node_executor;
pub mod registration;
pub mod tenant_module;
mod variables_provider_executor;

pub use cortenql_macros::{fragment, inject, provide, resolver};

#[cfg(test)]
mod tests;
