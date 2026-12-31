//! Writes the values of variables into the syntax of a field.
//!
//! What a resolver is told of a field can come from several plans, each with its own variables. So the fields must not
//! refer to them.
use std::sync::Arc;

use apollo_compiler::ast::{Argument, Directive, Field, InputValueDefinition, Type, Value};
use apollo_compiler::schema::ExtendedType;
use apollo_compiler::{Name, Node};
use cortenql_errors::error::InvalidArgumentError;
use cortenql_graphql::ast_node::AstNode;
use cortenql_graphql::scalars::scalar_type;
use cortenql_graphql::value_extensions::collect_variable_references;
use cortenql_graphql::values_resolver::argument_values;
use serde_json::Value as JsonValue;

use crate::api::engine_schema::EngineSchema;
use crate::api::JsonMap;
use crate::runtime::constraints::conditional_directive_variable_name;
use crate::runtime::execution::field_helpers::internal_error;
use crate::runtime::value::Outcome;

/// Replaces the variables in the arguments and directives of a field with their values.
///
/// Not those below the field. They may belong to another plan, with other variables.
///
/// An argument is coerced as a whole and then turned back into a literal. This way defaults of input fields, missing
/// variables, nulls and nested inputs get the values that they have in an execution.
pub struct VariableInliner {
    /// The schema that has the definitions of the directives and the types of the arguments.
    pub schema: EngineSchema,
    /// The coerced values of the variables.
    pub variables: Arc<JsonMap>,
    /// The arguments of the field in the schema.
    pub argument_definitions: Vec<Node<InputValueDefinition>>,
}

impl VariableInliner {
    /// The field with literals instead of variables. Gives the same field if there is nothing to replace.
    ///
    /// Fails if an argument cannot be coerced or a directive or argument is not defined in the schema.
    pub fn field(&self, field: &Node<Field>) -> Outcome<Node<Field>> {
        if !field.arguments.iter().any(|argument| has_variables(&argument.value))
            && !field.directives.iter().any(|directive| uses_variables(directive))
        {
            return Ok(field.clone());
        }
        let mut inlined = field.clone();
        let syntax = inlined.make_mut();
        syntax.arguments = self.arguments(&field.arguments, &self.argument_definitions)?;
        for directive in &mut syntax.directives.0 {
            if self.is_null_condition(directive) {
                // The specification takes null for false here, but `Boolean!` has no literal for null.
                let condition = directive.arguments[0].same_location(Value::Boolean(false));
                directive.make_mut().arguments[0].make_mut().value = condition;
            } else if uses_variables(directive) {
                let definition = self.schema.schema().directive_definitions.get(&directive.name);
                let definition = definition
                    .ok_or_else(|| InvalidArgumentError(format!("Directive @{} is not defined", directive.name)))?;
                let arguments = self.arguments(&directive.arguments, &definition.arguments)?;
                directive.make_mut().arguments = arguments;
            }
        }
        Ok(inlined)
    }

    /// Whether this is a `@skip` or `@include` whose variable is null.
    fn is_null_condition(&self, directive: &Directive) -> bool {
        let variable = conditional_directive_variable_name(directive).ok().flatten();
        variable.is_some_and(|name| self.variables.get(name.as_str()).is_some_and(JsonValue::is_null))
    }

    /// The arguments with literals instead of variables. An argument whose variable is not set is left out. Its default
    /// is not written, because the type of the object can have another one than the interface that has the field here.
    fn arguments(
        &self,
        arguments: &[Node<Argument>],
        definitions: &[Node<InputValueDefinition>],
    ) -> Outcome<Vec<Node<Argument>>> {
        if !arguments.iter().any(|argument| has_variables(&argument.value)) {
            return Ok(arguments.to_vec());
        }
        let values = argument_values(self.schema.schema(), definitions, arguments, &self.variables)?;
        let mut inlined = Vec::with_capacity(arguments.len());
        for argument in arguments {
            if !has_variables(&argument.value) {
                inlined.push(argument.clone());
                continue;
            }
            if matches!(&*argument.value, Value::Variable(name) if !self.variables.contains_key(name.as_str())) {
                continue;
            }
            let Some(value) = values.get(argument.name.as_str()) else { continue };
            let definition = definitions.iter().find(|definition| definition.name == argument.name);
            let definition =
                definition.ok_or_else(|| InvalidArgumentError(format!("Argument {} is not defined", argument.name)))?;
            let mut argument = argument.clone();
            argument.make_mut().value = self.literal(value, &definition.ty)?;
            inlined.push(argument);
        }
        Ok(inlined)
    }

    /// A coerced value as a literal of this input type. Fails for a value that does not fit the type.
    fn literal(&self, value: &JsonValue, expected_type: &Type) -> Outcome<Node<Value>> {
        if value.is_null() {
            return Ok(Node::new(Value::Null));
        }
        let name = match expected_type {
            Type::List(item) | Type::NonNullList(item) => {
                let values = match value {
                    JsonValue::Array(values) => &values[..],
                    single => std::slice::from_ref(single),
                };
                let literals = values.iter().map(|value| self.literal(value, item));
                return Ok(Node::new(Value::List(literals.collect::<Outcome<_>>()?)));
            }
            Type::Named(name) | Type::NonNullNamed(name) => name,
        };
        match self.schema.schema().types.get(name) {
            Some(ExtendedType::InputObject(definition)) => {
                let values = value.as_object();
                let values =
                    values.ok_or_else(|| internal_error(format!("Expected {name} to be represented as a map")))?;
                let mut fields = Vec::new();
                for field in definition.fields.values() {
                    if let Some(value) = values.get(field.name.as_str()) {
                        fields.push((field.name.clone(), self.literal(value, &field.ty)?));
                    }
                }
                Ok(Node::new(Value::Object(fields)))
            }
            Some(ExtendedType::Enum(_)) => {
                let value = value.as_str().and_then(|value| Name::new(value).ok());
                let value = value.ok_or_else(|| internal_error(format!("Expected {name} to be an enum value")))?;
                Ok(Node::new(Value::Enum(value)))
            }
            Some(ExtendedType::Scalar(_)) => scalar_type(name).value_to_literal(value),
            _ => Err(internal_error(format!("Unsupported input type {expected_type}"))),
        }
    }
}

/// Whether the value refers to a variable, at any depth.
fn has_variables(value: &Node<Value>) -> bool {
    !collect_variable_references(AstNode::Value(value)).is_empty()
}
/// Whether an argument of the directive refers to a variable.
fn uses_variables(directive: &Directive) -> bool {
    directive.arguments.iter().any(|argument| has_variables(&argument.value))
}
