//! Validates the default values that are global IDs.
//!
//! This is not a rule for the schema alone, because the codec of the service decides which texts are IDs.
use apollo_compiler::ast::{InputValueDefinition, Value};
use cortenql_errors::throwable::Throwable;
use cortenql_graphql::graphql_schema::{input_values, GraphQLSchema};
use cortenql_graphql::ids::{global_id_type_input, id_of_directive};
use cortenql_graphql::source_location::at;

use super::message_exceptions;
use crate::api::engine_schema::EngineSchema;
use crate::api::global_id_codec::GlobalIDCodec;

message_exceptions! {
    InvalidDefaultGlobalIDException,
}

/// Fails if a default value has something else than the ID of the right node where `@idOf` asks for one. Each request
/// that uses the default would fail.
pub fn validate_default_ids(schema: &EngineSchema, codec: &dyn GlobalIDCodec) -> Result<(), Throwable> {
    let schema = schema.schema();
    for (owner, input) in input_values(schema) {
        let Some(default) = &input.default_value else { continue };
        if let Some(problem) = problem(schema, codec, input, default) {
            let (default, name) = (default.serialize().no_indent(), &input.name);
            let place = at(input.location(), &schema.sources);
            let message = format!("Invalid default value {default} of '{name}' in '{owner}'{place}: {problem}");
            return Err(InvalidDefaultGlobalIDException(message).into());
        }
    }
    Ok(())
}

/// What is wrong with an ID in `value`, which `input` has as its value or as an item of it.
fn problem(
    schema: &GraphQLSchema,
    codec: &dyn GlobalIDCodec,
    input: &InputValueDefinition,
    value: &Value,
) -> Option<String> {
    let text = match value {
        Value::List(items) => return items.iter().find_map(|item| problem(schema, codec, input, item)),
        Value::Object(given) => {
            let fields = &schema.get_input_object(input.ty.inner_named_type())?.fields;
            return given.iter().find_map(|(name, value)| problem(schema, codec, fields.get(name)?, value));
        }
        Value::String(text) => text.clone(),
        Value::Int(number) => number.to_string(),
        _ => return None,
    };
    id_of_directive(&input.directives)?;
    let expected = global_id_type_input(input);
    let actual = match codec.deserialize(&text) {
        Ok(id) => id.type_name,
        Err(error) => return Some(format!("\"{text}\" is not a global ID: {error}")),
    };
    let object = schema.get_object(&actual);
    let fits = object.is_some_and(|object| {
        object.name == *expected || object.implements_interfaces.iter().any(|interface| interface.name == *expected)
    });
    (!fits).then(|| format!("\"{text}\" is an ID of the type {actual} and not of {expected}"))
}
