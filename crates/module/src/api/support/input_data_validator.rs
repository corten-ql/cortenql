//! Checks the data of an input object against its type.
use apollo_compiler::schema::InputObjectType;
use cortenql_engine::api::JsonMap;
use cortenql_errors::throwable::{IllegalStateException, Throwable};

/// Checks that all required fields have a value, and that a `@oneOf` type has exactly one field.
/// Does not look into nested inputs, since those are validated when they are built.
pub fn validate_fields(input_type: &InputObjectType, data: &JsonMap) -> Result<(), Throwable> {
    let type_name = &input_type.name;
    let invalid = |message: String| Err(IllegalStateException(message).into());
    if input_type.directives.has("oneOf") {
        let fields: Vec<_> = data.iter().filter(|(name, _)| input_type.fields.contains_key(name.as_str())).collect();
        let [(name, value)] = fields[..] else {
            let names: Vec<_> = fields.iter().map(|(name, _)| name.as_str()).collect();
            return invalid(format!(
                "Exactly one field must be set for @oneOf type {type_name}, but {} were: [{}]",
                names.len(),
                names.join(", ")
            ));
        };
        if value.is_null() {
            return invalid(format!("Field '{name}' for @oneOf type {type_name} must have a non-null value"));
        }
    }
    for (name, field) in &input_type.fields {
        // A default value is only for a missing field, not for null.
        let is_missing = data.get(name.as_str()).map_or(field.default_value.is_none(), |value| value.is_null());
        if field.ty.is_non_null() && is_missing {
            return invalid(format!("Field {type_name}.{name} is required"));
        }
    }
    Ok(())
}
