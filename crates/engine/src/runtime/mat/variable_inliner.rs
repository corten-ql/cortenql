//! Writes the values of variables into the syntax of a field.
//!
//! A materialization runs a field in another plan than the one it came from. That plan has its own variables,
//! so the field must not refer to those of the original plan any more.
use std::sync::Arc;

use apollo_compiler::ast::{Argument, Directive, Field, InputValueDefinition, Type, Value};
use apollo_compiler::schema::ExtendedType;
use apollo_compiler::{Name, Node};
use cortenql_errors::throwable::{IllegalArgumentException, IllegalStateException, Throwable};
use cortenql_graphql::ast_node::AstNode;
use cortenql_graphql::scalars::scalar_type;
use cortenql_graphql::value_extensions::collect_variable_references;
use cortenql_graphql::values_resolver::argument_values;
use serde_json::Value as JsonValue;

use crate::api::engine_schema::EngineSchema;
use crate::api::JsonMap;
use crate::runtime::constraints::conditional_directive_variable_name;
use crate::runtime::execution::collect_fields::{CollectedField, FieldDetails};
use crate::runtime::execution::parameters::ExecutionParameters;
use crate::runtime::query_plan;
use crate::runtime::value::Outcome;

/// Replaces the variables in the arguments and directives of a field with their values.
///
/// Not those below the field. They may belong to another plan, with other variables.
///
/// An argument is coerced as a whole and then turned back into a literal. This way defaults, missing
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
    /// For the field that the parameters are at, with their variables. Fails if the definition of the field is
    /// not known.
    pub fn new(parameters: &ExecutionParameters) -> Outcome<Self> {
        Ok(Self {
            schema: parameters.schema().clone(),
            variables: parameters.plan.coerced_variables.clone(),
            argument_definitions: parameters.step_info.field_definition()?.arguments.clone(),
        })
    }

    /// All occurrences of the field. Gives the same field if there is nothing to replace.
    pub fn collected_field(&self, field: &Arc<CollectedField>) -> Outcome<Arc<CollectedField>> {
        let mut is_changed = false;
        let mut occurrences = Vec::with_capacity(field.occurrences().len());
        for details in field.occurrences() {
            let syntax = self.field(&details.field.field)?;
            if syntax.ptr_eq(&details.field.field) {
                occurrences.push(details.clone());
                continue;
            }
            is_changed = true;
            let field = Arc::new(query_plan::Field { field: syntax, ..query_plan::Field::clone(&details.field) });
            occurrences.push(FieldDetails { field, ..details.clone() });
        }
        Ok(if is_changed { Arc::new(CollectedField::new(occurrences, self.schema.clone())) } else { field.clone() })
    }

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
                    .ok_or_else(|| IllegalArgumentException(format!("Directive @{} is not defined", directive.name)))?;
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

    /// The arguments with literals instead of variables. An argument that gets no value, because its variable
    /// is not set, is left out.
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
            // An argument whose variable is not set is the same as no argument.
            let Some(value) = values.get(argument.name.as_str()) else { continue };
            let definition = definitions.iter().find(|definition| definition.name == argument.name);
            let definition = definition
                .ok_or_else(|| IllegalArgumentException(format!("Argument {} is not defined", argument.name)))?;
            let mut argument = argument.clone();
            argument.make_mut().value = self.literal(value, &definition.ty)?;
            inlined.push(argument);
        }
        Ok(inlined)
    }

    /// A coerced value as a literal of this input type. Fails for a value that does not fit the type.
    fn literal(&self, value: &JsonValue, ty: &Type) -> Outcome<Node<Value>> {
        if value.is_null() {
            return Ok(Node::new(Value::Null));
        }
        let name = match ty {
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
                    values.ok_or_else(|| illegal_state(format!("Expected {name} to be represented as a map")))?;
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
                let value = value.ok_or_else(|| illegal_state(format!("Expected {name} to be an enum value")))?;
                Ok(Node::new(Value::Enum(value)))
            }
            Some(ExtendedType::Scalar(_)) => scalar_type(name).value_to_literal(value),
            _ => Err(illegal_state(format!("Unsupported input type {ty}"))),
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
/// An `IllegalStateException` with this message.
fn illegal_state(message: String) -> Throwable {
    IllegalStateException(message).into()
}
