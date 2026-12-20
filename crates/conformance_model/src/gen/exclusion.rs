//! What generators leave out because of a finding that is not fixed.
use std::collections::BTreeSet;

use serde_json::Value as JsonValue;

use crate::case::{Behaviour, Case, JsonMap, SchemaSpec, Selection, TypeKind, TypeRef};
use crate::scalars;

/// A nullable variable where null is not allowed, which a default makes valid, gets the value null.
pub const NULL_FOR_NON_NULL_POSITION: &str = "null_variable_in_non_null_position";
/// The same for the `if` of `@skip` and `@include`.
pub const NULL_FOR_CONDITION: &str = "null_variable_in_condition";
/// A variable has something else than a `DateTime`, not one field for `@oneOf`, or a field that its type does not have.
pub const VARIABLE_WITHOUT_RESPONSE: &str = "variable_without_response";
/// An item of a list is not an object or a list where it has to be, or an object of an impossible type.
pub const WRONG_ITEM: &str = "wrong_item";
/// A document gives null or a nullable variable to the field of a `@oneOf` input. Generated cases never do. The constant is
/// also in the message of `validity::check_document`.
pub const NULL_FOR_ONE_OF: &str = "null_for_one_of";
/// A view of some scopes loses a circle of types. `tests/schemas.rs` then accepts that there is no view.
pub const LOST_CIRCLE: &str = "lost_circle";
/// An operation gives a field the key that a required field has, though it is another one.
pub const SAME_KEY: &str = "same_key";
/// Access to a node that cannot be loaded can be denied.
pub const CHECKED_MISSING_NODE: &str = "checked_missing_node";
/// Every feature that [`super::GenConfig::excluded`] can have.
pub const EXCLUDABLE: &[&str] = &[
    NULL_FOR_NON_NULL_POSITION,
    NULL_FOR_CONDITION,
    VARIABLE_WITHOUT_RESPONSE,
    WRONG_ITEM,
    NULL_FOR_ONE_OF,
    LOST_CIRCLE,
    SAME_KEY,
    CHECKED_MISSING_NODE,
];

/// Whether the case has the feature. Shrinking can lead from one problem to another one, and a known one would hide
/// what was found. It does not make values null, so this only knows the other features.
pub fn shows(case: &Case, feature: &str) -> bool {
    match feature {
        VARIABLE_WITHOUT_RESPONSE => correct_variables(&mut case.clone()),
        CHECKED_MISSING_NODE => correct_nodes(&mut case.clone()),
        SAME_KEY => correct_keys(&mut case.clone()),
        WRONG_ITEM => correct_items(&mut case.clone()),
        _ => false,
    }
}

/// Takes back the behaviours of the case that give such an item. Says whether there were any.
pub fn correct_items(case: &mut Case) -> bool {
    let Case { schema, resolvers, data, .. } = case;
    let resolvers = resolvers.iter_mut().filter_map(|spec| Some((spec.coordinate.split_once('.')?, &mut spec.result)));
    let data = data.iter_mut().map(|spec| ((&*spec.object.type_name, &*spec.field), &mut spec.result));
    let mut is_changed = false;
    for ((type_name, field), behaviour) in resolvers.chain(data) {
        let (Behaviour::Raw { at, .. }, Some(field)) = (&*behaviour, schema.field(type_name, field)) else { continue };
        let items = at.iter().try_fold(&field.ty, |ty, _| match ty.nullable() {
            TypeRef::List(item) => Some(&**item),
            TypeRef::Named(_) | TypeRef::NonNull(_) => None,
        });
        let is_checked = |ty: &TypeRef| matches!(ty.nullable(), TypeRef::List(_)) || schema.is_composite(ty.name());
        if !at.is_empty() && items.is_some_and(is_checked) {
            *behaviour = Behaviour::World;
            is_changed = true;
        }
    }
    is_changed
}

/// Makes such nodes loadable. Says whether there were any.
pub fn correct_nodes(case: &mut Case) -> bool {
    let Case { schema, nodes, checkers, .. } = case;
    let mut is_changed = false;
    for node in nodes.iter_mut().filter(|node| !node.missing.is_empty()) {
        let is_for_it = |on: &str| match on.split_once('.') {
            Some((type_name, field)) => {
                schema.field(type_name, field).is_some_and(|field| schema.is_possible(field.ty.name(), &node.type_name))
            }
            None => on == node.type_name,
        };
        if checkers.iter().any(|checker| is_for_it(&checker.on)) {
            node.missing.clear();
            is_changed = true;
        }
    }
    is_changed
}

/// Gives such fields another key. Says whether there were any. Required fields have aliases that nothing else uses, so
/// this is about names.
pub fn correct_keys(case: &mut Case) -> bool {
    fn visit(selections: &mut [Selection], change: &mut impl FnMut(&str, &mut Option<String>)) {
        for selection in selections {
            match selection {
                Selection::Field(field) => {
                    change(&field.name, &mut field.alias);
                    visit(&mut field.selections, change);
                }
                Selection::Inline { selections, .. } => visit(selections, change),
                Selection::Spread { .. } => {}
            }
        }
    }
    let mut names = BTreeSet::new();
    let resolvers = case.resolvers.iter_mut().map(|resolver| &mut resolver.requires);
    for requires in resolvers.chain(case.checkers.iter_mut().map(|checker| &mut checker.requires)) {
        for selections in [&mut requires.object, &mut requires.query] {
            visit(selections, &mut |name, alias| names.extend(alias.is_none().then(|| name.to_owned())));
        }
    }
    let mut is_changed = false;
    let mut change = |name: &str, alias: &mut Option<String>| {
        if let Some(alias) = alias.as_mut().filter(|alias| *alias != name && names.contains(*alias)) {
            alias.push('_');
            is_changed = true;
        }
    };
    let operations = case.operation.operations.iter_mut().map(|operation| &mut operation.selections);
    let fragments = case.operation.fragments.iter_mut().map(|fragment| &mut fragment.selections);
    operations.chain(fragments).for_each(|selections| visit(selections, &mut change));
    is_changed
}

/// Replaces what is wrong in this way in the variables of the case. Says whether there was anything.
pub fn correct_variables(case: &mut Case) -> bool {
    let Case { schema, operation, variables, .. } = case;
    let operations = operation.operations.iter();
    let definitions: Vec<_> = operations.flat_map(|operation| &operation.variables).collect();
    correct_fields(schema, &definitions.iter().map(|input| (&*input.name, &input.ty)).collect::<Vec<_>>(), variables)
}
fn correct_fields(schema: &SchemaSpec, definitions: &[(&str, &TypeRef)], values: &mut JsonMap) -> bool {
    let mut is_changed = false;
    for (name, ty) in definitions {
        if let Some(value) = values.get_mut(*name) {
            is_changed |= correct(schema, ty, value);
        }
    }
    is_changed
}
fn correct(schema: &SchemaSpec, ty: &TypeRef, value: &mut JsonValue) -> bool {
    match (ty.nullable(), value) {
        (_, JsonValue::Null) => false,
        (TypeRef::List(item), JsonValue::Array(items)) => {
            // All of them, so not `any`.
            items.iter_mut().filter_map(|value| correct(schema, item, value).then_some(())).count() > 0
        }
        (TypeRef::List(item), single) => correct(schema, item, single),
        (TypeRef::Named(name), value) if name == "DateTime" => {
            let is_wrong = scalars::from_variable(name, value).is_none();
            if is_wrong {
                *value = "2020-01-01T10:00:00Z".into();
            }
            is_wrong
        }
        (TypeRef::Named(name), JsonValue::Object(values)) => {
            let Some(TypeKind::Input { one_of, fields }) = schema.get(name) else { return false };
            let before = values.clone();
            values.retain(|name, _| fields.iter().any(|field| field.name == *name));
            if *one_of && (values.len() != 1 || values.values().all(JsonValue::is_null)) {
                values.clear();
                // Generated types have a field for which this finds something. Otherwise the case stays wrong.
                let simple = fields.iter().find_map(|field| Some((field.name.clone(), simple(schema, &field.ty)?)));
                values.extend(simple);
            }
            let fields: Vec<_> = fields.iter().map(|field| (&*field.name, &field.ty)).collect();
            correct_fields(schema, &fields, values) || *values != before
        }
        _ => false,
    }
}

/// A value of the type that has no input objects.
fn simple(schema: &SchemaSpec, ty: &TypeRef) -> Option<JsonValue> {
    let TypeRef::Named(name) = ty.nullable() else { return Some(JsonValue::Array(Vec::new())) };
    match schema.get(name) {
        Some(TypeKind::Enum { values }) => Some(values[0].as_str().into()),
        Some(_) => None,
        None => {
            let values = ["1", "\"2020-01-01\"", "\"2020-01-01T10:00:00Z\"", "\"10:00:00Z\""];
            values.iter().find_map(|value| scalars::from_variable(name, &serde_json::from_str(value).ok()?))
        }
    }
}
