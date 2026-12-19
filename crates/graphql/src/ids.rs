//! Which fields hold global IDs, and of which type.
use apollo_compiler::ast::{Directive, DirectiveList, FieldDefinition, InputValueDefinition};
use apollo_compiler::schema::ObjectType;
use apollo_compiler::Node;

const ID_OF: &str = "idOf";

/// True for the `id` field of a `Node` implementation and for any field with `@idOf`.
pub fn is_global_id(field: &FieldDefinition, parent_type: &ObjectType) -> bool {
    field.name == "id" && parent_type.implements_interfaces.iter().any(|i| i.name == "Node")
        || id_of_directive(&field.directives).is_some()
}

/// Whether this argument or input field carries `@idOf`.
#[cfg(test)]
pub(crate) fn is_global_id_input(field: &InputValueDefinition) -> bool {
    id_of_directive(&field.directives).is_some()
}

/// The type a global ID field refers to. Only call this when [`is_global_id`] holds.
#[cfg(test)]
pub(crate) fn global_id_type(field: &FieldDefinition, parent_type: &ObjectType) -> String {
    debug_assert!(is_global_id(field, parent_type), "{} is not a global ID field", field.name);
    id_of_directive(&field.directives).map_or_else(|| parent_type.name.to_string(), type_argument)
}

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
