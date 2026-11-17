//! What tenants write resolvers with.
//!
//! The generated code has a Rust type for each GraphQL type and a marker type for each field, such
//! as `character::FilmCount`. A marker stands for its field wherever upstream uses reflection: to
//! read a value, to look into selections, and to say which field a resolver is for.
/// The generated code refers to this crate by name.
#[cfg(test)]
extern crate self as vd_tenant_api;

pub mod batching;
pub mod connection;
pub mod context;
pub mod enums;
pub mod global_id;
pub mod input;
pub mod input_value;
pub mod json;
pub mod object;
pub mod object_builder;
pub mod output_value;
pub mod reflect;
pub mod resolver;
pub mod resolver_context;
pub mod scalars;
pub mod selection_set;
pub mod variables;
mod macros;

/// Used by the macros.
#[doc(hidden)]
pub mod reexports {
    pub use apollo_compiler::ast::Type;
    pub use serde_json::Value as JsonValue;
    pub use vd_engine_api::engine_schema::EngineSchema;
    pub use vd_engine_api::engine_value::EngineValue;
    pub use vd_engine_api::JsonMap;
    pub use vd_tenant_shared::input_type_factory::{arguments_input_type, input_object_type};

    pub type InputObjectType = apollo_compiler::Node<apollo_compiler::schema::InputObjectType>;
}

/// The failure of a resolver, the counterpart of a Kotlin exception. Any error can become one with
/// [`Throwable::from_error`].
pub use vd_shared_errors::throwable::Throwable;
pub use vd_tenant_shared::connection_arguments_support::OffsetLimit;

pub type Result<T, E = Throwable> = std::result::Result<T, E>;

#[cfg(test)]
mod tests;
