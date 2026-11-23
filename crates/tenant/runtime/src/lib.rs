//! Makes the resolvers of tenants available to the engine.
/// The macros refer to this crate by name.
#[cfg(test)]
extern crate self as vd_tenant_runtime;

mod field_executor;
mod node_executor;
pub mod registration;
pub mod tenant_module;
mod variables_provider_executor;

pub use vd_tenant_macros::resolver;

#[cfg(test)]
mod tests;
