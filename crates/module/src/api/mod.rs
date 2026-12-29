//! What the resolvers of a module are written with.
//!
//! The generated code has a Rust type for each GraphQL type and a marker type for each field, such
//! as `character::FilmCount`. A marker stands for its field wherever upstream uses reflection: to
//! read a value, to look into selections, and to say which field a resolver is for.
//!
//! The main entry points:
//!
//! - [`resolver`]: what a resolver returns, [`FieldResult`](resolver::FieldResult) and
//!   [`NodeResult`](resolver::NodeResult), the same for batches, and [`Requirements`](resolver::Requirements) for the
//!   fields that a resolver needs before it runs.
//! - [`resolver_context`]: what a resolver gets, [`FieldContext`](resolver_context::FieldContext) and
//!   [`NodeContext`](resolver_context::NodeContext): arguments, required values, selections, and references to
//!   nodes.
//! - [`global_id`]: [`GlobalID`](global_id::GlobalID), the ID of a node.
//! - [`connection`]: [`ConnectionBuilder`](connection::ConnectionBuilder), which fills in the pages of a
//!   connection.
//! - [`selection_set`] and [`batching`]: what a selective resolver can ask about the selections.
//! - [`variables`]: values for the variables of operations and of required selections.
//! - [`scalars`]: the Rust types of the scalars.
//! - [`Error`] and [`Result`]: the error of a resolver.
//!
//! The other modules ([`object`], [`object_builder`], [`input`], [`input_value`], [`output_value`],
//! [`reflect`], [`enums`], [`json`], [`support`]) hold what the generated types are made of. Resolvers use them
//! through the generated types.
pub mod batching;
pub mod connection;
pub mod context;
pub mod enums;
pub mod global_id;
pub mod input;
pub mod input_value;
pub mod json;
mod macros;
pub use crate::{graphql_abstract, graphql_enum, graphql_fields, graphql_input, graphql_object};
pub mod object;
pub mod object_builder;
pub mod output_value;
pub mod reflect;
pub mod resolver;
pub mod resolver_context;
pub mod scalars;
pub mod selection_set;
pub mod support;
pub mod variables;

/// Used by the macros.
#[doc(hidden)]
pub mod reexports {
    pub use crate::api::support::input_type_factory::{arguments_input_type, input_object_type};
    pub use apollo_compiler::ast::Type;
    pub use cortenql_engine::api::engine_schema::EngineSchema;
    pub use cortenql_engine::api::engine_value::EngineValue;
    pub use cortenql_engine::api::JsonMap;
    pub use serde_json::Value as JsonValue;

    pub type InputObjectType = apollo_compiler::Node<apollo_compiler::schema::InputObjectType>;
}

pub use crate::api::support::connection_arguments_support::OffsetLimit;
/// The failure of a resolver. Any error becomes one with `?`. For a message that clients read, use
/// [`Error::message`].
pub use cortenql_errors::error::Error;
/// The old name of [`Error`], until all crates use the new one.
#[doc(hidden)]
pub use cortenql_errors::error::Error as Throwable;

/// The result of a resolver and of most calls of this API: `Result<T>` fails with an [`Error`].
pub type Result<T, E = Error> = std::result::Result<T, E>;

#[cfg(test)]
mod tests;
