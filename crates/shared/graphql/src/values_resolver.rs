//! Coerces the arguments in a document to the types in the schema. This is the part of graphql-java's
//! `ValuesResolver` that handles arguments.
use std::fmt;

use apollo_compiler::ast::{Argument, InputValueDefinition, Type, Value};
use apollo_compiler::schema::{ExtendedType, InputObjectType};
use apollo_compiler::{Node, Schema};
use serde_json::{Map, Value as JsonValue};
use vd_shared_errors::throwable::{IllegalStateException, Throwable, ViaductException};

use crate::scalars::{parse_enum_literal, scalar_type};

type JsonMap = Map<String, JsonValue>;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NonNullableValueCoercedAsNullException(pub String);
impl fmt::Display for NonNullableValueCoercedAsNullException {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}
impl std::error::Error for NonNullableValueCoercedAsNullException {}
impl ViaductException for NonNullableValueCoercedAsNullException {}

/// The value of a `@oneOf` input does not have exactly one field, or that field is null.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OneOfException(pub String);
impl fmt::Display for OneOfException {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}
impl std::error::Error for OneOfException {}
impl ViaductException for OneOfException {}

/// The values of the defined arguments. An argument that has neither a value nor a default is left out.
/// `variables` must be coerced already, and the document should be valid.
pub fn argument_values(
    schema: &Schema,
    definitions: &[Node<InputValueDefinition>],
    arguments: &[Node<Argument>],
    variables: &JsonMap,
) -> Result<JsonMap, Throwable> {
    let mut coerced = JsonMap::new();
    for definition in definitions {
        // As graphql-java, the last one wins.
        let literal = arguments.iter().rfind(|argument| argument.name == definition.name).map(|a| &*a.value);
        let value = input_value(schema, definition, literal, variables)?;
        if value.as_ref().is_none_or(JsonValue::is_null) && definition.ty.is_non_null() {
            let InputValueDefinition { name, ty, .. } = &**definition;
            let message = format!("Argument '{name}' has coerced Null value for NonNull type '{ty}'");
            return Err(NonNullableValueCoercedAsNullException(message).into());
        }
        let Some(value) = value else { continue };
        if has_value(literal, variables) {
            validate_one_of(schema, &definition.ty, &value, literal)?;
        }
        coerced.insert(definition.name.to_string(), value);
    }
    Ok(coerced)
}

/// A variable that is not set counts as no value.
fn has_value(literal: Option<&Value>, variables: &JsonMap) -> bool {
    match literal {
        None => false,
        Some(Value::Variable(name)) => variables.contains_key(name.as_str()),
        Some(_) => true,
    }
}

/// The value of an argument or input field, or else its default. `None` if it has neither.
fn input_value(
    schema: &Schema,
    definition: &InputValueDefinition,
    literal: Option<&Value>,
    variables: &JsonMap,
) -> Result<Option<JsonValue>, Throwable> {
    let ty = &definition.ty;
    match literal.filter(|_| has_value(literal, variables)) {
        Some(literal) => literal_to_internal_value(schema, ty, literal, variables).map(Some),
        None => {
            let default = definition.default_value.as_ref();
            default.map(|default| literal_to_internal_value(schema, ty, default, &JsonMap::new())).transpose()
        }
    }
}

/// The internal value of a literal of the given type. Variables that are not set become null.
pub fn literal_to_internal_value(
    schema: &Schema,
    ty: &Type,
    literal: &Value,
    variables: &JsonMap,
) -> Result<JsonValue, Throwable> {
    match literal {
        Value::Variable(name) => return Ok(variables.get(name.as_str()).cloned().unwrap_or_default()),
        Value::Null => return Ok(JsonValue::Null),
        _ => {}
    }
    let name = match ty {
        Type::List(item) | Type::NonNullList(item) => {
            return match literal {
                Value::List(values) => {
                    values.iter().map(|value| literal_to_internal_value(schema, item, value, variables)).collect()
                }
                single => Ok(vec![literal_to_internal_value(schema, item, single, variables)?].into()),
            };
        }
        Type::Named(name) | Type::NonNullNamed(name) => name,
    };
    match schema.types.get(name) {
        Some(ExtendedType::Scalar(_)) => scalar_type(name).parse_literal(literal, variables),
        Some(ExtendedType::Enum(definition)) => parse_enum_literal(definition, literal),
        Some(ExtendedType::InputObject(definition)) => input_object(schema, definition, literal, variables),
        _ => Ok(JsonValue::Null),
    }
}

fn input_object(
    schema: &Schema,
    definition: &InputObjectType,
    literal: &Value,
    variables: &JsonMap,
) -> Result<JsonValue, Throwable> {
    let Value::Object(literal) = literal else {
        let message = format!("The literal {literal} is not an object of type '{}'", definition.name);
        return Err(IllegalStateException(message).into());
    };
    let mut coerced = JsonMap::new();
    for field in definition.fields.values() {
        let literal = literal.iter().rfind(|(name, _)| *name == field.name).map(|(_, value)| &**value);
        let value = input_value(schema, field, literal, variables)?;
        if value.as_ref().is_none_or(JsonValue::is_null) && field.ty.is_non_null() {
            let message = "Internal error: should never happen: Should have been validated before";
            return Err(IllegalStateException(message.into()).into());
        }
        if let Some(value) = value {
            coerced.insert(field.name.to_string(), value);
        }
    }
    Ok(coerced.into())
}

/// Checks the `@oneOf` inputs in a coerced value. `literal` is what it was made from.
fn validate_one_of(
    schema: &Schema,
    ty: &Type,
    value: &JsonValue,
    literal: Option<&Value>,
) -> Result<(), Throwable> {
    if let (Type::List(item) | Type::NonNullList(item), JsonValue::Array(values), Some(Value::List(literals))) =
        (ty, value, literal)
    {
        for (value, literal) in values.iter().zip(literals) {
            validate_one_of(schema, item, value, Some(literal))?;
        }
    }
    let (Type::Named(name) | Type::NonNullNamed(name), JsonValue::Object(values)) = (ty, value) else {
        return Ok(());
    };
    let Some(definition) = schema.get_input_object(name) else { return Ok(()) };
    if definition.directives.has("oneOf") {
        // For a literal this counts the fields as written, including those whose variable is not set.
        let names: Vec<&str> = match literal {
            Some(Value::Object(fields)) => fields.iter().map(|(name, _)| name.as_str()).collect(),
            _ => values.keys().map(String::as_str).collect(),
        };
        let [field] = names[..] else {
            let message = format!("Exactly one key must be specified for OneOf type '{name}'.");
            return Err(OneOfException(message).into());
        };
        if values.get(field).is_none_or(JsonValue::is_null) {
            return Err(OneOfException(format!("OneOf type field '{name}.{field}' must be non-null.")).into());
        }
    }
    for field in definition.fields.values() {
        let Some(value) = values.get(field.name.as_str()) else { continue };
        let literal = match literal {
            Some(Value::Object(fields)) => match fields.iter().find(|(name, _)| *name == field.name) {
                Some((_, literal)) => Some(&**literal),
                None => continue,
            },
            other => other,
        };
        validate_one_of(schema, &field.ty, value, literal)?;
    }
    Ok(())
}
