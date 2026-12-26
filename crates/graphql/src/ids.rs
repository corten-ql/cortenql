//! Which fields hold global IDs, and of which type.
use apollo_compiler::ast::{Directive, DirectiveList, InputValueDefinition};
use apollo_compiler::Node;

const ID_OF: &str = "idOf";

/// Input fields never fall back to the parent type. Panics when `@idOf` is missing.
pub fn global_id_type_input(field: &InputValueDefinition) -> String {
    type_argument(id_of_directive(&field.directives).expect("field has no @idOf directive"))
}

/// The `@idOf` directive among `directives`, if there is one.
pub fn id_of_directive(directives: &DirectiveList) -> Option<&Node<Directive>> {
    directives.get(ID_OF)
}

/// The `type` argument of an `@idOf` directive. Panics when it is missing or not a string.
fn type_argument(directive: &Node<Directive>) -> String {
    let value = directive.specified_argument_by_name("type").and_then(|v| v.as_str());
    value.expect("a valid schema gives @idOf a type argument").to_owned()
}
