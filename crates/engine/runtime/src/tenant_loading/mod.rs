//! Loads the resolvers and checkers of a service, and validates them against the schema.
use std::fmt;

use apollo_compiler::ast::OperationType;
use vd_engine_api::engine_schema::EngineSchema;

pub mod checker_validators;
pub mod dispatcher_registry_factory;
pub mod execution_registry_config_source_collector;
pub mod executor_validator;
pub mod missing_resolver_validator;
pub mod module_config_bootstrapper;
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
    pub type_name: String,
    pub field_name: Option<String>,
}
impl TypeOrFieldCoordinate {
    pub fn field(type_name: impl Into<String>, field_name: impl Into<String>) -> Self {
        Self { type_name: type_name.into(), field_name: Some(field_name.into()) }
    }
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

fn query_type_name(schema: &EngineSchema) -> &str {
    schema.schema().root_operation(OperationType::Query).map_or("Query", |name| name.as_str())
}

/// Whether the fields of this type are mutations.
fn has_mutation_fields(schema: &EngineSchema, type_name: &str) -> bool {
    schema.schema().root_operation(OperationType::Mutation).is_some_and(|name| name == type_name)
        || schema.is_mutation_namespace_type(type_name)
}

/// Exceptions that only have a message.
macro_rules! message_exceptions {
    ($($name:ident,)*) => {
        $(#[derive(Debug, Clone, PartialEq, Eq)]
        pub struct $name(pub String);
        impl std::fmt::Display for $name {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                f.write_str(&self.0)
            }
        }
        impl std::error::Error for $name {}
        impl vd_shared_errors::throwable::ViaductException for $name {})*
    };
}
use message_exceptions;
