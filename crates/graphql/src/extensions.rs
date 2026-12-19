//! Small helpers on schema fields and selections that do not belong to a larger module.
//!
//! [`is_parent_field`] reads the `@parent` directive declared by `default_schema_factory`, and
//! [`add_type_name`] rewrites selections so that every object in a result reports its type.
use apollo_compiler::ast::{Field, FieldDefinition, Selection};
use apollo_compiler::{name, Node};

use crate::default_schema_factory::DefaultDirective;

/// Whether this field is marked with the `@parent` directive.
pub fn is_parent_field(field: &FieldDefinition) -> bool {
    field.directives.has(DefaultDirective::Parent.directive_name())
}

/// Adds `__typename` to these selections and, recursively, to those below them that have none.
/// Fragment spreads are left as they are.
pub fn add_type_name(selections: &[Selection]) -> Vec<Selection> {
    let mut result: Vec<Selection> = selections.to_vec();
    for selection in &mut result {
        match selection {
            Selection::InlineFragment(fragment) => {
                let with_type_name = add_type_name(&fragment.selection_set);
                fragment.make_mut().selection_set = with_type_name;
            }
            Selection::Field(field) if !field.selection_set.is_empty() => {
                let with_type_name = add_type_name(&field.selection_set);
                field.make_mut().selection_set = with_type_name;
            }
            _ => {}
        }
    }
    if !result.iter().any(|selection| selection.as_field().is_some_and(|field| field.name == "__typename")) {
        result.push(Selection::Field(Node::new(Field {
            alias: None,
            name: name!("__typename"),
            arguments: Vec::new(),
            directives: Default::default(),
            selection_set: Vec::new(),
        })));
    }
    result
}
