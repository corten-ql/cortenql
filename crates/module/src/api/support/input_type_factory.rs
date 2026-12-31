//! Finds the input types behind the inputs and arguments.
use apollo_compiler::ast::DirectiveLocation;
use apollo_compiler::schema::{Component, ExtendedType, InputObjectType};
use apollo_compiler::{Name, Node};
use cortenql_engine::api::engine_schema::EngineSchema;
use cortenql_errors::error::{Error, InvalidArgumentError};

fn invalid(message: String) -> Error {
    InvalidArgumentError(message).into()
}

/// An input type with the arguments of a field as its fields. It is not part of the schema. Keeps
/// the directives that can also be on an input field.
pub fn arguments_input_type(
    name: &str,
    type_name: &str,
    field_name: &str,
    schema: &EngineSchema,
) -> Result<Node<InputObjectType>, Error> {
    let schema = schema.schema();
    let type_definition =
        schema.types.get(type_name).ok_or_else(|| invalid(format!("Type {type_name} not in schema.")))?;
    let object =
        type_definition.as_object().ok_or_else(|| invalid(format!("Type {type_name} is not an object type.")))?;
    let field = object.fields.get(field_name);
    let field = field.ok_or_else(|| invalid(format!("Field {type_name}.{field_name} not found.")))?;
    if field.arguments.is_empty() {
        return Err(invalid(format!("No arguments found for field {field_name} on type.")));
    }
    let fields = field.arguments.iter().map(|argument| {
        let mut field = (**argument).clone();
        field.directives.retain(|directive| {
            let definition = schema.directive_definitions.get(&directive.name);
            definition.is_some_and(|it| it.locations.contains(&DirectiveLocation::InputFieldDefinition))
        });
        (argument.name.clone(), Component::new(field))
    });
    Ok(Node::new(InputObjectType {
        description: None,
        name: Name::new(name).map_err(|error| InvalidArgumentError(error.to_string()))?,
        directives: Default::default(),
        fields: fields.collect(),
    }))
}

/// The input type with this name in the schema. Fails with an `InvalidArgumentError` if there is no such
/// type or if it is not an input type.
pub fn input_object_type(name: &str, schema: &EngineSchema) -> Result<Node<InputObjectType>, Error> {
    match schema.schema().types.get(name) {
        Some(ExtendedType::InputObject(input_type)) => Ok(input_type.clone()),
        Some(_) => Err(invalid(format!("Type {name} is not an input type."))),
        None => Err(invalid(format!("Type {name} does not exist in schema."))),
    }
}
