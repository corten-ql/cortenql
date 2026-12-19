//! Makes the resolvers of tenants available to the engine.
/// `#[resolver]` refers to this crate as `viaduct::tenant_runtime`.
#[cfg(test)]
extern crate self as viaduct;
#[cfg(test)]
mod tenant_runtime {
    pub use crate::registration;
}

mod field_executor;
mod node_executor;
pub mod registration;
pub mod tenant_module;
mod variables_provider_executor;

pub use viaduct_macros::resolver;

#[cfg(test)]
mod tests;
