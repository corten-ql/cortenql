//! Coercion of variable values that is more lenient than the specification.
//!
//! `execute` uses it for the variables of an operation, and `field_helpers::VariableSource` for the
//! variables of child plans.
use apollo_compiler::ast::Type;
use apollo_compiler::schema::ExtendedType;
use apollo_compiler::Schema;
use cortenql_errors::throwable::Throwable;
use cortenql_graphql::scalars::{java_string, scalar_type, LONG};
use serde_json::Value;

/// Accepts the looser values that clients and tenants rely on, such as `"true"` for a boolean.
/// For use with [`coerce_variable_values`](cortenql_graphql::values_resolver::coerce_variable_values).
///
/// Tenants also pass values that were coerced before. A `Long` and an enum value are therefore turned back into
/// strings. A `DateTime` is a string already, and stays as it is with all digits of its seconds.
pub fn legacy_input_interceptor(schema: &Schema, ty: &Type, value: &Value) -> Result<Value, Throwable> {
    let (Type::Named(name) | Type::NonNullNamed(name)) = ty else { return Ok(value.clone()) };
    match schema.types.get(name) {
        Some(ExtendedType::Enum(_)) => Ok(java_string(value).into()),
        Some(ExtendedType::Scalar(_)) if name == LONG.name => Ok(java_string(value).into()),
        Some(ExtendedType::Scalar(_)) => Ok(scalar_type(name).migrate_legacy_value(value)),
        _ => Ok(value.clone()),
    }
}
