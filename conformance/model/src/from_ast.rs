//! The operations of a case from a document that did not come from the generator.
use apollo_compiler::ast::{self, Definition, DirectiveList, Document};

use crate::case::{
    Condition, ConditionKind, FieldSelection, FragmentDefinition, InputSpec, InputValue, OperationDefinition,
    OperationKind, OperationSpec, Selection,
};

impl InputValue {
    /// The value of a literal.
    pub fn from_ast(value: &ast::Value) -> Self {
        match value {
            ast::Value::Null => Self::Null,
            ast::Value::Enum(name) => Self::Enum(name.to_string()),
            ast::Value::Variable(name) => Self::Variable(name.to_string()),
            ast::Value::String(text) => Self::String(text.clone()),
            ast::Value::Boolean(value) => Self::Boolean(*value),
            ast::Value::Int(number) => {
                number.try_to_i32().map_or_else(|_| Self::Number(number.as_str().to_owned()), Self::Int)
            }
            ast::Value::Float(number) => Self::Number(number.as_str().to_owned()),
            ast::Value::List(items) => Self::List(items.iter().map(|item| Self::from_ast(item)).collect()),
            ast::Value::Object(fields) => {
                Self::Object(fields.iter().map(|(name, value)| (name.to_string(), Self::from_ast(value))).collect())
            }
        }
    }
}
impl OperationSpec {
    /// The operations and fragments of a document. It has no place for other directives than `@skip` and
    /// `@include`, which are left out.
    pub fn from_ast(document: &Document) -> Self {
        let (mut operations, mut fragments) = (Vec::new(), Vec::new());
        for definition in &document.definitions {
            match definition {
                Definition::OperationDefinition(operation) => operations.push(OperationDefinition {
                    kind: match operation.operation_type {
                        ast::OperationType::Mutation => OperationKind::Mutation,
                        ast::OperationType::Subscription => OperationKind::Subscription,
                        ast::OperationType::Query => OperationKind::Query,
                    },
                    name: operation.name.as_ref().map(ToString::to_string),
                    variables: operation.variables.iter().map(|variable| from_variable(variable)).collect(),
                    selections: from_selections(&operation.selection_set),
                }),
                Definition::FragmentDefinition(fragment) => fragments.push(FragmentDefinition {
                    name: fragment.name.to_string(),
                    on: fragment.type_condition.to_string(),
                    selections: from_selections(&fragment.selection_set),
                }),
                _ => {}
            }
        }
        Self { operations, fragments, operation_name: None }
    }
}
fn from_variable(variable: &ast::VariableDefinition) -> InputSpec {
    InputSpec {
        name: variable.name.to_string(),
        ty: variable.ty.to_string().parse().expect("it is printed as it is parsed"),
        default: variable.default_value.as_ref().map(|value| InputValue::from_ast(value)),
    }
}
fn from_selections(selections: &[ast::Selection]) -> Vec<Selection> {
    let selection = |selection: &ast::Selection| match selection {
        ast::Selection::Field(field) => Selection::Field(FieldSelection {
            alias: field.alias.as_ref().map(ToString::to_string),
            name: field.name.to_string(),
            arguments: field.arguments.iter().map(|a| (a.name.to_string(), InputValue::from_ast(&a.value))).collect(),
            conditions: from_directives(&field.directives),
            selections: from_selections(&field.selection_set),
        }),
        ast::Selection::FragmentSpread(spread) => Selection::Spread {
            fragment: spread.fragment_name.to_string(),
            conditions: from_directives(&spread.directives),
        },
        ast::Selection::InlineFragment(inline) => Selection::Inline {
            on: inline.type_condition.as_ref().map(ToString::to_string),
            conditions: from_directives(&inline.directives),
            selections: from_selections(&inline.selection_set),
        },
    };
    selections.iter().map(selection).collect()
}
fn from_directives(directives: &DirectiveList) -> Vec<Condition> {
    let condition = |directive: &ast::Directive| {
        let kind = match directive.name.as_str() {
            "skip" => ConditionKind::Skip,
            "include" => ConditionKind::Include,
            _ => return None,
        };
        Some(Condition { kind, value: InputValue::from_ast(directive.specified_argument_by_name("if")?) })
    };
    directives.iter().filter_map(|directive| condition(directive)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gen::GenConfig;

    #[test]
    fn a_printed_document_is_read_again() {
        for seed in 0..300 {
            let operation = GenConfig::default().generate(seed).operation;
            let document = Document::parse(operation.to_document(), "document").unwrap();
            let again = OperationSpec::from_ast(&document);
            assert_eq!(operation.to_document(), again.to_document());
        }
    }
}
