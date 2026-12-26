//! Coerces arguments and variables to the types in the schema. This is the part of graphql-java's
//! `ValuesResolver` that Viaduct uses.
use std::fmt;

use apollo_compiler::ast::{Argument, InputValueDefinition, Type, Value, VariableDefinition};
use apollo_compiler::schema::{ExtendedType, InputObjectType};
use apollo_compiler::{Name, Node, Schema};
use cortenql_errors::throwable::{CortenQLException, IllegalStateException, Throwable};
use serde_json::{Map, Value as JsonValue};

use crate::scalars::{parse_enum_literal, parse_enum_value, scalar_type, type_name, CoercingException, CoercionStage};

/// A JSON object: argument or variable names to their values.
type JsonMap = Map<String, JsonValue>;

/// A null, or no value at all, was given where the type is non-null.
///
/// The string is the message, which names the argument, variable or field.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NonNullableValueCoercedAsNullException(pub String);
impl fmt::Display for NonNullableValueCoercedAsNullException {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}
impl std::error::Error for NonNullableValueCoercedAsNullException {}
impl CortenQLException for NonNullableValueCoercedAsNullException {}

/// The value of a `@oneOf` input does not have exactly one field, or that field is null.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OneOfException(pub String);
impl fmt::Display for OneOfException {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}
impl std::error::Error for OneOfException {}
impl CortenQLException for OneOfException {}

/// The value of an input object has a field that its type does not define.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InputMapDefinesTooManyFieldsException(pub String);
impl fmt::Display for InputMapDefinesTooManyFieldsException {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}
impl std::error::Error for InputMapDefinesTooManyFieldsException {}
impl CortenQLException for InputMapDefinesTooManyFieldsException {}

/// The value of a variable does not fit its type, or it is missing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InvalidVariableException {
    /// The name of the variable, without the `$`.
    pub variable: Name,
    /// The message of the underlying coercion failure.
    pub message: String,
    /// Whether the failure was a null where the type is non-null. graphql-java then keeps the class
    /// `NonNullableValueCoercedAsNullException`, and so does [`class_name`](CortenQLException::class_name).
    pub coerced_null: bool,
}
impl fmt::Display for InvalidVariableException {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Variable '{}' has an invalid value: {}", self.variable, self.message)
    }
}
impl std::error::Error for InvalidVariableException {}
impl CortenQLException for InvalidVariableException {
    fn class_name(&self) -> &'static str {
        if self.coerced_null {
            "NonNullableValueCoercedAsNullException"
        } else {
            "InvalidVariableException"
        }
    }
}

/// The values of the defined arguments. An argument that has neither a value nor a default is left out.
/// `variables` must be coerced already, and the document should be valid.
///
/// Arguments that are passed but not defined are ignored. Fails with a
/// [`NonNullableValueCoercedAsNullException`] when a non-null argument ends up null or missing, with a
/// [`OneOfException`] for a bad `@oneOf` input, and with a `CoercingException` when a literal does not fit
/// its scalar or enum type.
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
///
/// A single value for a list type becomes a list of one. A named type that is not a scalar, enum or input
/// object in the schema gives null. Fails with a `CoercingException` when a scalar or enum literal does not
/// fit, with an `IllegalStateException` when an input object type gets a literal that is not an object, and
/// with a [`NonNullableValueCoercedAsNullException`] when a non-null field of it or a non-null item of a list
/// ends up null.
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
            let coerce_item = |literal: &Node<Value>| {
                let value = literal_to_internal_value(schema, item, literal, variables)?;
                // A variable that is not set stays null, as in upstream. Only a subquery can have one here.
                if value.is_null() && item.is_non_null() && has_value(Some(literal), variables) {
                    let message = format!("List item has coerced Null value for NonNull type '{item}'");
                    return Err(NonNullableValueCoercedAsNullException(message).into());
                }
                Ok(value)
            };
            return match literal {
                Value::List(values) => values.iter().map(coerce_item).collect(),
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

/// The internal value of an input object literal: every defined field that has a value or a default.
/// Fields of the literal that the type does not define are ignored.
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
            // Validation allows a nullable variable here if it or the field has a default. It can still be null.
            let message = format!("Field '{}' has coerced Null value for NonNull type '{}'", field.name, field.ty);
            return Err(NonNullableValueCoercedAsNullException(message).into());
        }
        if let Some(value) = value {
            coerced.insert(field.name.to_string(), value);
        }
    }
    Ok(coerced.into())
}

/// Checks the `@oneOf` inputs in a coerced value. `literal` is what it was made from.
fn validate_one_of(schema: &Schema, ty: &Type, value: &JsonValue, literal: Option<&Value>) -> Result<(), Throwable> {
    if let (Type::List(item) | Type::NonNullList(item), JsonValue::Array(values)) = (ty, value) {
        for (index, value) in values.iter().enumerate() {
            let literal = match literal {
                Some(Value::List(literals)) => literals.get(index).map(|literal| &**literal),
                // A single value is a list of one, so its literal is that of the item.
                literal => literal,
            };
            validate_one_of(schema, item, value, literal)?;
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

// ---- Variables ----

/// The values of the defined variables. A variable that has neither a value nor a default is left out.
///
/// `raw` holds the values as the request gave them. An explicit null is kept for a nullable variable, also
/// when it has a default.
///
/// Fails with an [`InvalidVariableException`] when a value does not fit its type or a non-null variable is
/// null or missing. Other failures, such as a [`OneOfException`] or an
/// [`InputMapDefinesTooManyFieldsException`], are returned as they are.
pub fn coerce_variable_values<'a>(
    schema: &Schema,
    definitions: impl IntoIterator<Item = &'a VariableDefinition>,
    raw: &JsonMap,
) -> Result<JsonMap, Throwable> {
    variable_values(schema, definitions, raw, Defaults::FillIn)
}

/// Checks the values that a request gives to the defined variables, and fails as [`coerce_variable_values`] does.
///
/// It does not look at the default values of variables and input fields. The schema of a client can hide an enum value
/// that is a default, and a request that leaves the field out is still a valid one.
pub fn check_variable_values<'a>(
    schema: &Schema,
    definitions: impl IntoIterator<Item = &'a VariableDefinition>,
    raw: &JsonMap,
) -> Result<(), Throwable> {
    variable_values(schema, definitions, raw, Defaults::LeaveOut).map(drop)
}

/// What to do with a variable or an input field that has no value but a default.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Defaults {
    FillIn,
    LeaveOut,
}

fn variable_values<'a>(
    schema: &Schema,
    definitions: impl IntoIterator<Item = &'a VariableDefinition>,
    raw: &JsonMap,
    defaults: Defaults,
) -> Result<JsonMap, Throwable> {
    let mut coerced = JsonMap::new();
    for VariableDefinition { name, ty, default_value, .. } in definitions {
        let value = match (raw.get(name.as_str()), default_value) {
            (None, Some(_)) if defaults == Defaults::LeaveOut => continue,
            (None, Some(default)) => literal_to_internal_value(schema, ty, default, &JsonMap::new()),
            (None | Some(JsonValue::Null), _) if ty.is_non_null() => {
                let message = format!("Variable '{name}' has coerced Null value for NonNull type '{ty}'");
                Err(NonNullableValueCoercedAsNullException(message).into())
            }
            (None, None) => continue,
            (Some(value), _) => external_value(schema, ty, value, defaults),
        };
        let value = value.map_err(|failure| {
            let is_parse_failure =
                failure.downcast_ref::<CoercingException>().is_some_and(|e| e.stage == CoercionStage::ParseValue);
            if !is_parse_failure && !failure.is::<NonNullableValueCoercedAsNullException>() {
                return failure;
            }
            let coerced_null = failure.is::<NonNullableValueCoercedAsNullException>();
            InvalidVariableException { variable: name.clone(), message: (*failure).to_string(), coerced_null }.into()
        })?;
        coerced.insert(name.to_string(), value);
    }
    Ok(coerced)
}

/// The internal value of a value from outside, such as that of a variable.
///
/// A single value for a list type becomes a list of one. Input objects get their defaults filled in and
/// their `@oneOf` rule checked. Fails with a [`NonNullableValueCoercedAsNullException`] for a null where the
/// type is non-null, with a `CoercingException` at the `ParseValue` stage when a value does not fit, with an
/// [`InputMapDefinesTooManyFieldsException`] for an unknown input field, and with an `IllegalStateException`
/// when the type is not an input type of the schema.
pub fn external_to_internal_value(schema: &Schema, ty: &Type, value: &JsonValue) -> Result<JsonValue, Throwable> {
    external_value(schema, ty, value, Defaults::FillIn)
}

fn external_value(schema: &Schema, ty: &Type, value: &JsonValue, defaults: Defaults) -> Result<JsonValue, Throwable> {
    if value.is_null() {
        if ty.is_non_null() {
            // graphql-java: `NonNullableValueCoercedAsNullException(GraphQLType)`
            let message = format!("Coerced Null value for NonNull type '{ty}'");
            return Err(NonNullableValueCoercedAsNullException(message).into());
        }
        return Ok(JsonValue::Null);
    }
    let name = match ty {
        Type::List(item) | Type::NonNullList(item) => {
            let coerce = |value| external_value(schema, item, value, defaults);
            return match value {
                JsonValue::Array(values) => values.iter().map(coerce).collect(),
                single => Ok(vec![coerce(single)?].into()),
            };
        }
        Type::Named(name) | Type::NonNullNamed(name) => name,
    };
    match schema.types.get(name) {
        Some(ExtendedType::Scalar(_)) => scalar_type(name).parse_value(value),
        Some(ExtendedType::Enum(definition)) => parse_enum_value(definition, value),
        Some(ExtendedType::InputObject(definition)) => {
            let JsonValue::Object(fields) = value else {
                let message = format!(
                    "Expected type 'Map' but was '{}'. Variables for input objects must be an instance of type 'Map'.",
                    type_name(value)
                );
                return Err(CoercingException { stage: CoercionStage::ParseValue, message }.into());
            };
            let value = external_input_object(schema, definition, fields, defaults)?.into();
            validate_one_of(schema, ty, &value, None)?;
            Ok(value)
        }
        _ => Err(IllegalStateException(format!("'{name}' is not an input type")).into()),
    }
}

/// The internal value of an input object from outside: every defined field that has a value, or a
/// default that is to be filled in.
fn external_input_object(
    schema: &Schema,
    definition: &InputObjectType,
    values: &JsonMap,
    defaults: Defaults,
) -> Result<JsonMap, Throwable> {
    if let Some(unknown) = values.keys().find(|name| !definition.fields.contains_key(name.as_str())) {
        // graphql-java has this space at the end.
        let message = format!(
            "The variables input contains a field name '{unknown}' that is not defined for input object type '{}' ",
            definition.name
        );
        return Err(InputMapDefinesTooManyFieldsException(message).into());
    }
    let mut coerced = JsonMap::new();
    for field in definition.fields.values() {
        let (name, ty) = (&field.name, &*field.ty);
        let value = match (values.get(name.as_str()), &field.default_value) {
            (None, Some(_)) if defaults == Defaults::LeaveOut => continue,
            (None, Some(default)) => literal_to_internal_value(schema, ty, default, &JsonMap::new())?,
            (None | Some(JsonValue::Null), _) if ty.is_non_null() => {
                let message = format!("Field '{name}' has coerced Null value for NonNull type '{ty}'");
                return Err(NonNullableValueCoercedAsNullException(message).into());
            }
            (None, None) => continue,
            (Some(value), _) => external_value(schema, ty, value, defaults)?,
        };
        coerced.insert(name.to_string(), value);
    }
    Ok(coerced)
}
