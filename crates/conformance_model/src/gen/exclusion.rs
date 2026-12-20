//! What generators leave out because of a finding that is not fixed.
use std::collections::{BTreeMap, BTreeSet};

use serde_json::Value as JsonValue;

use crate::case::MUTATION;
use crate::case::{
    Behaviour, Case, FieldSelection, FragmentDefinition, InputSpec, JsonMap, ObjectId, OperationDefinition,
    Requirement, SchemaSpec, Selection, TypeKind, TypeRef, WorldValue,
};
use crate::scalars;

/// A nullable variable where null is not allowed, which a default makes valid, gets the value null.
pub const NULL_FOR_NON_NULL_POSITION: &str = "null_variable_in_non_null_position";
/// An argument that may not be null has a default in an interface, but not in an object type that implements it.
pub const DEFAULT_ONLY_IN_INTERFACE: &str = "default_only_in_interface";
/// The same for the `if` of `@skip` and `@include`.
pub const NULL_FOR_CONDITION: &str = "null_variable_in_condition";
/// A variable has something else than a `DateTime`, not one field for `@oneOf`, or a field that its type does not have.
pub const VARIABLE_WITHOUT_RESPONSE: &str = "variable_without_response";
/// An item of a list is not an object or a list where it has to be, or an object of an impossible type.
pub const WRONG_ITEM: &str = "wrong_item";
/// A document gives null or a nullable variable to the field of a `@oneOf` input. Generated cases never do. The constant is
/// also in the message of `validity::check_document`.
pub const NULL_FOR_ONE_OF: &str = "null_for_one_of";
/// Two object types have different kinds of fields with the same key, and one of them is `__typename`. The constant is
/// also in the message of `validity::check_document`.
pub const SHAPE_OF_TYPENAME: &str = "shape_of_typename";
/// A view of some scopes loses a circle of types. `tests/schemas.rs` then accepts that there is no view.
pub const LOST_CIRCLE: &str = "lost_circle";
/// An operation gives a field the key that a required field has, though it is another one.
pub const SAME_KEY: &str = "same_key";
/// Access to a node that cannot be loaded can be denied.
pub const CHECKED_MISSING_NODE: &str = "checked_missing_node";
/// There is a selective resolver, and an object fails when a field with objects is read.
pub const FAILING_FIELD_IN_SELECTIVE_RESULT: &str = "failing_field_in_selective_result";
/// There is a selective resolver, and a list has objects of several types.
pub const MIXED_LIST_IN_SELECTIVE_RESULT: &str = "mixed_list_in_selective_result";
/// There is a selective resolver, and a field requires something whose object can come from a field with the same name.
pub const REQUIREMENT_OF_FIELD_IN_ITSELF: &str = "requirement_of_field_in_itself";
/// There is a selective resolver, and an argument or a field of an input is a `BigDecimal`.
pub const BIG_DECIMAL_WITH_SELECTIVE: &str = "big_decimal_argument_with_selective_resolver";
/// Resolvers give references, and an object can be without any selection.
pub const REFERENCE_WITHOUT_SELECTIONS: &str = "reference_without_selections";
/// An object in a subquery can be without any selection.
pub const SUBQUERY_WITH_EMPTY_OBJECT: &str = "subquery_with_empty_object";
/// A request with a selective resolver is freed. This is about the runtime of the tests and not about cases.
pub const FREED_SELECTIVE_REQUEST: &str = "freed_selective_request";
/// A request is freed if several threads work on it. This is about the runtime of the tests too.
pub const FREED_REQUEST_ON_THREADS: &str = "freed_request_on_threads";
/// Every feature that [`super::GenConfig::excluded`] can have.
pub const EXCLUDABLE: &[&str] = &[
    NULL_FOR_NON_NULL_POSITION,
    DEFAULT_ONLY_IN_INTERFACE,
    NULL_FOR_CONDITION,
    VARIABLE_WITHOUT_RESPONSE,
    WRONG_ITEM,
    NULL_FOR_ONE_OF,
    SHAPE_OF_TYPENAME,
    LOST_CIRCLE,
    SAME_KEY,
    CHECKED_MISSING_NODE,
    FAILING_FIELD_IN_SELECTIVE_RESULT,
    MIXED_LIST_IN_SELECTIVE_RESULT,
    REQUIREMENT_OF_FIELD_IN_ITSELF,
    BIG_DECIMAL_WITH_SELECTIVE,
    REFERENCE_WITHOUT_SELECTIONS,
    SUBQUERY_WITH_EMPTY_OBJECT,
    FREED_SELECTIVE_REQUEST,
    FREED_REQUEST_ON_THREADS,
];

/// How to take a feature out of a case. Says whether the case had it.
type Correction = fn(&mut Case) -> bool;
/// The features that can be taken out of a finished case, in the order in which that is done.
pub const CORRECTIONS: &[(&str, Correction)] = &[
    (BIG_DECIMAL_WITH_SELECTIVE, correct_big_decimals),
    (FAILING_FIELD_IN_SELECTIVE_RESULT, correct_failures),
    (MIXED_LIST_IN_SELECTIVE_RESULT, correct_lists),
    (REQUIREMENT_OF_FIELD_IN_ITSELF, correct_recursion),
    (CHECKED_MISSING_NODE, correct_nodes),
    (SAME_KEY, correct_keys),
    (VARIABLE_WITHOUT_RESPONSE, correct_variables),
    (WRONG_ITEM, correct_items),
    (REFERENCE_WITHOUT_SELECTIONS, correct_references),
    (SUBQUERY_WITH_EMPTY_OBJECT, correct_subqueries),
    (DEFAULT_ONLY_IN_INTERFACE, correct_defaults),
];

/// Whether the case has the feature. Shrinking can lead from one problem to another one, and a known one would hide
/// what was found. It does not make values null, so this only knows features with a correction.
pub fn shows(case: &Case, feature: &str) -> bool {
    CORRECTIONS.iter().any(|(name, correct)| *name == feature && correct(&mut case.clone()))
}

/// Selects `__typename` on every object below these selections. Says whether one was without it.
fn complete(selections: &mut [Selection]) -> bool {
    let mut is_changed = false;
    for selection in selections {
        is_changed |= match selection {
            Selection::Field(field) if field.selections.is_empty() => false,
            Selection::Field(FieldSelection { selections, .. }) => {
                let (alias, name, arguments) = (None, "__typename".to_owned(), Vec::new());
                let (conditions, below) = Default::default();
                let own = Selection::Field(FieldSelection { alias, name, arguments, conditions, selections: below });
                let is_there = selections.contains(&own);
                if !is_there {
                    selections.push(own);
                }
                complete(selections) || !is_there
            }
            Selection::Inline { selections, .. } => complete(selections),
            Selection::Spread { .. } => false,
        }
    }
    is_changed
}
/// Gives the object type the default of the interface. Says whether one was missing.
fn correct_defaults(case: &mut Case) -> bool {
    let before = case.schema.clone();
    let mut is_changed = false;
    for ty in &mut case.schema.types {
        let TypeKind::Object { implements, fields } = &mut ty.kind else { continue };
        for field in fields {
            for argument in field.arguments.iter_mut().filter(|it| it.default.is_none() && it.ty.is_non_null()) {
                let above = implements.iter().filter_map(|interface| before.field(interface, &field.name));
                let mut above = above.flat_map(|field| &field.arguments).filter(|it| it.name == argument.name);
                argument.default = above.find_map(|it| it.default.clone());
                is_changed |= argument.default.is_some();
            }
        }
    }
    is_changed
}
/// Completes all selections, if the objects can be references.
fn correct_references(case: &mut Case) -> bool {
    if !case.is_by_reference {
        return false;
    }
    let resolvers = case.resolvers.iter_mut().map(|resolver| &mut resolver.requires);
    let requires = resolvers.chain(case.checkers.iter_mut().map(|checker| &mut checker.requires));
    let operation = &mut case.operation;
    let operations = operation.operations.iter_mut().map(|operation| &mut operation.selections);
    let fragments = operation.fragments.iter_mut().map(|fragment| &mut fragment.selections);
    let sets = requires.flat_map(|requires| [&mut requires.object, &mut requires.query]);
    // All of them, so not `any`.
    sets.chain(operations).chain(fragments).filter_map(|set| complete(set).then_some(())).count() > 0
}
fn correct_subqueries(case: &mut Case) -> bool {
    let mutations = case.resolvers.iter_mut().filter(|resolver| resolver.coordinate.starts_with("Mutation."));
    mutations.filter_map(|resolver| complete(&mut resolver.requires.query).then_some(())).count() > 0
}

/// Takes back the behaviours of the case that give such an item. Says whether there were any.
fn correct_items(case: &mut Case) -> bool {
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

/// Makes such fields readable. Says whether there were any.
fn correct_failures(case: &mut Case) -> bool {
    let is_selective = is_selective(case);
    let Case { schema, data, .. } = case;
    let mut is_changed = false;
    for spec in data.iter_mut().filter(|spec| is_selective && matches!(spec.result, Behaviour::Fail(_))) {
        let field = schema.field(&spec.object.type_name, &spec.field);
        if field.is_some_and(|field| schema.is_composite(field.ty.name())) {
            spec.result = Behaviour::World;
            is_changed = true;
        }
    }
    is_changed
}

/// Puts the first object of such a list in place of those of other types. Says whether there were any.
fn correct_lists(case: &mut Case) -> bool {
    fn visit(value: &mut WorldValue, first: &mut Option<ObjectId>) -> bool {
        match value {
            WorldValue::List(items) => items.iter_mut().fold(false, |is_changed, item| visit(item, first) | is_changed),
            WorldValue::Object(id) => {
                let first = first.get_or_insert_with(|| id.clone());
                let is_changed = first.type_name != id.type_name;
                if is_changed {
                    id.clone_from(first);
                }
                is_changed
            }
            WorldValue::Null | WorldValue::Scalar(_) => false,
        }
    }
    if !is_selective(case) {
        return false;
    }
    let values = case.world.objects.iter_mut().flat_map(|object| object.fields.values_mut());
    values.fold(false, |is_changed, value| visit(value, &mut None) | is_changed)
}
/// Takes such requirements away. Says whether there were any.
fn correct_recursion(case: &mut Case) -> bool {
    if !is_selective(case) {
        return false;
    }
    let Case { schema, resolvers, checkers, .. } = case;
    let resolvers = resolvers.iter_mut().map(|resolver| (&*resolver.coordinate, &mut resolver.requires));
    let checkers = checkers.iter_mut().map(|checker| (&*checker.on, &mut checker.requires));
    let mut is_changed = false;
    for (on, requires) in resolvers.chain(checkers).filter(|(_, requires)| !requires.is_empty()) {
        let Some((type_name, name)) = on.split_once('.') else { continue };
        let mut above = schema.types.iter().filter_map(|ty| schema.field(&ty.name, name));
        if above.any(|field| schema.is_possible(field.ty.name(), type_name)) {
            *requires = Requirement::default();
            is_changed = true;
        }
    }
    is_changed
}
/// Makes no resolver selective in such a case. Says whether it is one.
fn correct_big_decimals(case: &mut Case) -> bool {
    let is_big = |inputs: &[InputSpec]| inputs.iter().any(|input| input.ty.name() == "BigDecimal");
    let is_found = is_selective(case)
        && case.schema.types.iter().any(|ty| match &ty.kind {
            TypeKind::Object { fields, .. } | TypeKind::Interface { fields, .. } => {
                fields.iter().any(|field| is_big(&field.arguments))
            }
            TypeKind::Input { fields, .. } => is_big(fields),
            TypeKind::Union { .. } | TypeKind::Enum { .. } => false,
        });
    if is_found {
        make_unselective(case);
    }
    is_found
}
/// Finding 020: the time that a selective resolver takes grows with the product of how often the fields around a field
/// are repeated. Nothing else ends such a case, so this is always left out.
pub fn limit_repetition(case: &mut Case) {
    const LIMIT: usize = 8;
    let operations = &case.operation;
    let repeats = |operation: &OperationDefinition| copies(&[&operation.selections], &operations.fragments) > LIMIT;
    if is_selective(case) && operations.operations.iter().any(repeats) {
        make_unselective(case);
    }
}
/// How many times the most repeated field is there, if each occurrence of a field gets everything that all of them
/// select.
fn copies(sets: &[&Vec<Selection>], fragments: &[FragmentDefinition]) -> usize {
    fn collect<'a>(
        selections: &'a [Selection],
        fragments: &'a [FragmentDefinition],
        fields: &mut BTreeMap<&'a str, Vec<&'a Vec<Selection>>>,
    ) {
        for selection in selections {
            match selection {
                Selection::Field(field) if field.selections.is_empty() => {}
                Selection::Field(field) => fields.entry(field.key()).or_default().push(&field.selections),
                Selection::Inline { selections, .. } => collect(selections, fragments, fields),
                Selection::Spread { fragment, .. } => {
                    let found = fragments.iter().find(|candidate| candidate.name == *fragment);
                    found.into_iter().for_each(|found| collect(&found.selections, fragments, fields));
                }
            }
        }
    }
    let mut fields = BTreeMap::new();
    sets.iter().for_each(|selections| collect(selections, fragments, &mut fields));
    fields.values().map(|below| below.len() * copies(below, fragments)).max().unwrap_or(1)
}
fn make_unselective(case: &mut Case) {
    case.resolvers.iter_mut().for_each(|resolver| resolver.is_selective = false);
    case.nodes.iter_mut().for_each(|node| node.is_selective = false);
}
fn is_selective(case: &Case) -> bool {
    case.resolvers.iter().any(|resolver| resolver.is_selective) || case.nodes.iter().any(|node| node.is_selective)
}

/// Makes such nodes loadable. Says whether there were any. The type check of a reference is part of loading it, so it
/// must let resolvers read.
fn correct_nodes(case: &mut Case) -> bool {
    let Case { schema, nodes, checkers, is_by_reference, .. } = case;
    let mut is_changed = false;
    for checker in checkers.iter_mut().filter(|checker| *is_by_reference && !checker.on.contains('.')) {
        is_changed |= !checker.is_for_clients_only || !checker.requires.is_empty();
        checker.is_for_clients_only = true;
        checker.requires = Requirement::default();
    }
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
fn correct_keys(case: &mut Case) -> bool {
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
    // Below a field of the mutation, a field of the query with the same name can have the same path.
    let Case { schema, resolvers, checkers, .. } = case;
    let resolvers = resolvers.iter_mut().map(|resolver| &mut resolver.requires);
    for requires in resolvers.chain(checkers.iter_mut().map(|checker| &mut checker.requires)) {
        visit(&mut requires.query, &mut |name, alias| {
            if alias.is_none() && schema.field(MUTATION, name).is_some() {
                *alias = Some(format!("{name}_of_query"));
                is_changed = true;
            }
        });
    }
    is_changed
}

/// Replaces what is wrong in this way in the variables of the case. Says whether there was anything.
fn correct_variables(case: &mut Case) -> bool {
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
