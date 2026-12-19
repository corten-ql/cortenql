//! Prints selections for error messages.
use apollo_compiler::ast::{Definition, Document, OperationDefinition, OperationType, Selection};
use apollo_compiler::Node;

/// The selections as indented text in braces, for error messages.
pub(crate) fn print_selections(selections: &[Selection]) -> String {
    let mut document = Document::new();
    document.definitions.push(Definition::OperationDefinition(Node::new(OperationDefinition {
        operation_type: OperationType::Query,
        name: None,
        variables: Vec::new(),
        directives: Default::default(),
        selection_set: selections.to_vec(),
    })));
    document.to_string().trim_end().to_owned()
}
