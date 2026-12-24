//! Loads the resolvers and checkers of a service, and validates them against the schema.
//!
//! This runs once, when a service is built:
//!
//! 1. Each module is described by a `module_resolvers::ModuleResolvers`: the fields and node types that
//!    it resolves, and how to create their executors.
//! 2. `dispatcher_registry_factory::DispatcherRegistryFactory` creates the executors of all modules, asks the
//!    checker factory for the checkers of every field and object type, and wraps them into the dispatchers of a
//!    `DispatcherRegistry`.
//! 3. `executor_validator::ExecutorValidator` then checks every executor and everything that it requires. The
//!    rules are small `validator::Validator`s: `resolver_validators`, `checker_validators`,
//!    `required_selections_validators` (with `required_selection_set_graph` for cycles) and
//!    `variable_validators`. `missing_resolver_validator` can also demand a resolver for everything that is
//!    marked with `@resolver`.
//!
//! `default_id_validator` checks the default values in the schema that are global IDs.
//!
//! The first failure stops the build of the service. Only a module that fails with a `ModuleException`
//! is skipped with a warning.
use std::fmt;

use apollo_compiler::ast::OperationType;

use crate::api::engine_schema::EngineSchema;

pub mod checker_validators;
pub mod default_id_validator;
pub mod dispatcher_registry_factory;
pub mod executor_validator;
pub mod missing_resolver_validator;
pub mod module_resolvers;
pub mod required_selection_set_graph;
pub mod required_selections_validators;
pub mod resolver_validators;
mod type_compatibility;
pub mod validator;
pub mod variable_validators;

#[cfg(test)]
mod tests;

/// A field, or an object type if there is no field name.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct TypeOrFieldCoordinate {
    /// The name of the type, or of the type that has the field.
    pub type_name: String,
    /// `None` for the coordinate of a type.
    pub field_name: Option<String>,
}
impl TypeOrFieldCoordinate {
    /// The coordinate of a field.
    pub fn field(type_name: impl Into<String>, field_name: impl Into<String>) -> Self {
        Self { type_name: type_name.into(), field_name: Some(field_name.into()) }
    }
    /// The coordinate of a type.
    pub fn of_type(type_name: impl Into<String>) -> Self {
        Self { type_name: type_name.into(), field_name: None }
    }
}
/// Like `Type.field` or `Type`.
impl fmt::Display for TypeOrFieldCoordinate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.type_name)?;
        self.field_name.iter().try_for_each(|field| write!(f, ".{field}"))
    }
}

/// The name of the query type of the schema, or `Query` if it declares none.
fn query_type_name(schema: &EngineSchema) -> &str {
    schema.schema().root_operation(OperationType::Query).map_or("Query", |name| name.as_str())
}

/// Whether the fields of this type are mutations: it is the mutation type or a mutation namespace.
fn has_mutation_fields(schema: &EngineSchema, type_name: &str) -> bool {
    schema.schema().root_operation(OperationType::Mutation).is_some_and(|name| name == type_name)
        || schema.is_mutation_namespace_type(type_name)
}

/// Declares exceptions that only have a message: a public tuple struct around a `String` for each name.
macro_rules! message_exceptions {
    ($($name:ident,)*) => {
        $(/// A failed validation at startup, with its message.
        #[derive(Debug, Clone, PartialEq, Eq)]
        pub struct $name(pub String);
        impl std::fmt::Display for $name {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                f.write_str(&self.0)
            }
        }
        impl std::error::Error for $name {}
        impl cortenql_errors::throwable::CortenQLException for $name {})*
    };
}
use message_exceptions;
