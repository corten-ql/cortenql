//! The coercion of input values: sections 3.5, 3.9 to 3.12, 6.1.2 and 6.4.1 of the specification.
use serde_json::{Map, Value as JsonValue};

use crate::case::{FieldSelection, FieldSpec, InputSpec, InputValue, JsonMap, SchemaSpec, TypeKind, TypeRef};

/// The value does not fit its type.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DoesNotFit;
type Coerced = Result<JsonValue, DoesNotFit>;

/// `CoerceVariableValues`
pub fn coerce_variable_values(
    schema: &SchemaSpec,
    definitions: &[InputSpec],
    given: &JsonMap,
) -> Result<JsonMap, DoesNotFit> {
    let mut coerced = Map::new();
    for definition in definitions {
        let value = match (given.get(&definition.name), &definition.default) {
            (None, Some(default)) => Some(coerce_constant(schema, &definition.ty, default)?),
            (None, None) if definition.ty.is_non_null() => return Err(DoesNotFit),
            (None, None) => None,
            (Some(value), _) => Some(coerce_json(schema, &definition.ty, value)?),
        };
        coerced.extend(value.map(|value| (definition.name.clone(), value)));
    }
    Ok(coerced)
}

/// `CoerceArgumentValues`
pub fn coerce_argument_values(
    schema: &SchemaSpec,
    definition: &FieldSpec,
    field: &FieldSelection,
    variables: &JsonMap,
) -> Result<JsonMap, DoesNotFit> {
    coerce_inputs(schema, &definition.arguments, &field.arguments, variables)
}

/// Arguments and the fields of an input object have the same rules.
fn coerce_inputs(
    schema: &SchemaSpec,
    definitions: &[InputSpec],
    given: &[(String, InputValue)],
    variables: &JsonMap,
) -> Result<JsonMap, DoesNotFit> {
    let mut coerced = Map::new();
    for definition in definitions {
        let literal = given.iter().find(|(name, _)| *name == definition.name).map(|(_, value)| value);
        // A variable without a value counts as if nothing had been given.
        let literal = literal.filter(|value| match value {
            InputValue::Variable(name) => variables.contains_key(name),
            _ => true,
        });
        let value = match (literal, &definition.default) {
            (Some(literal), _) => Some(coerce_literal(schema, &definition.ty, literal, variables)?),
            (None, Some(default)) => Some(coerce_constant(schema, &definition.ty, default)?),
            (None, None) if definition.ty.is_non_null() => return Err(DoesNotFit),
            (None, None) => None,
        };
        coerced.extend(value.map(|value| (definition.name.clone(), value)));
    }
    Ok(coerced)
}

/// The value of a literal without variables.
fn coerce_constant(schema: &SchemaSpec, ty: &TypeRef, literal: &InputValue) -> Coerced {
    coerce_literal(schema, ty, literal, &Map::new())
}

/// The value of a literal in a document. Variables in it are already coerced.
fn coerce_literal(schema: &SchemaSpec, ty: &TypeRef, literal: &InputValue, variables: &JsonMap) -> Coerced {
    if let InputValue::Variable(name) = literal {
        // In a list, a variable without a value is a null.
        let value = variables.get(name).cloned().unwrap_or(JsonValue::Null);
        return if value.is_null() && ty.is_non_null() { Err(DoesNotFit) } else { Ok(value) };
    }
    if *literal == InputValue::Null {
        return if ty.is_non_null() { Err(DoesNotFit) } else { Ok(JsonValue::Null) };
    }
    let name = match ty.nullable() {
        TypeRef::List(item) => {
            return match literal {
                InputValue::List(items) => {
                    items.iter().map(|value| coerce_literal(schema, item, value, variables)).collect()
                }
                single => Ok(JsonValue::Array(vec![coerce_literal(schema, item, single, variables)?])),
            }
        }
        ty => ty.name(),
    };
    Ok(match (name, schema.get(name), literal) {
        ("Int", _, InputValue::Int(value)) => (*value).into(),
        ("Float", _, InputValue::Int(value)) => (*value).into(),
        ("Float", _, InputValue::Float(value)) => (*value).into(),
        ("String" | "ID", _, InputValue::String(value)) => value.as_str().into(),
        ("ID", _, InputValue::Int(value)) => value.to_string().into(),
        ("Boolean", _, InputValue::Boolean(value)) => (*value).into(),
        (_, Some(TypeKind::Enum { values }), InputValue::Enum(value)) if values.contains(value) => {
            value.as_str().into()
        }
        (_, Some(TypeKind::Input { one_of, fields }), InputValue::Object(given)) => {
            let is_known = |(name, _): &(String, _)| fields.iter().any(|field| field.name == *name);
            if !given.iter().all(is_known) {
                return Err(DoesNotFit);
            }
            let coerced = coerce_inputs(schema, fields, given, variables)?;
            check_one_of(*one_of, given.len(), coerced)?
        }
        _ => return Err(DoesNotFit),
    })
}

/// The value of a variable as the client sent it.
fn coerce_json(schema: &SchemaSpec, ty: &TypeRef, value: &JsonValue) -> Coerced {
    if value.is_null() {
        return if ty.is_non_null() { Err(DoesNotFit) } else { Ok(JsonValue::Null) };
    }
    let name = match ty.nullable() {
        TypeRef::List(item) => {
            return match value {
                JsonValue::Array(items) => items.iter().map(|value| coerce_json(schema, item, value)).collect(),
                single => Ok(JsonValue::Array(vec![coerce_json(schema, item, single)?])),
            }
        }
        ty => ty.name(),
    };
    let is_int = || value.as_i64().is_some_and(|value| i32::try_from(value).is_ok());
    Ok(match (name, schema.get(name), value) {
        ("Int", _, JsonValue::Number(_)) if is_int() => value.clone(),
        ("Float", _, JsonValue::Number(_)) => value.clone(),
        ("String" | "ID", _, JsonValue::String(_)) => value.clone(),
        ("ID", _, JsonValue::Number(number)) if number.as_i64().is_some() => number.to_string().into(),
        ("Boolean", _, JsonValue::Bool(_)) => value.clone(),
        (_, Some(TypeKind::Enum { values }), JsonValue::String(name)) if values.contains(name) => value.clone(),
        (_, Some(TypeKind::Input { one_of, fields }), JsonValue::Object(given)) => {
            if !given.keys().all(|name| fields.iter().any(|field| field.name == *name)) {
                return Err(DoesNotFit);
            }
            let coerced = coerce_variable_values(schema, fields, given)?;
            check_one_of(*one_of, given.len(), coerced)?
        }
        _ => return Err(DoesNotFit),
    })
}

/// A `@oneOf` input has exactly one field, and that is not null.
fn check_one_of(one_of: bool, given: usize, coerced: JsonMap) -> Coerced {
    let is_one = given == 1 && coerced.len() == 1 && coerced.values().all(|value| !value.is_null());
    if one_of && !is_one {
        return Err(DoesNotFit);
    }
    Ok(JsonValue::Object(coerced))
}
