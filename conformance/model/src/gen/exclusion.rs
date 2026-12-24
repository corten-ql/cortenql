//! What generators leave out because of a finding that is not fixed.
use std::collections::{BTreeMap, BTreeSet};

use crate::case::MUTATION;
use crate::case::{
    is_root, print_arguments, Behaviour, Case, FieldSelection, Requirement, Selection, TypeKind, TypeRef,
    VariableSource,
};

/// A nullable variable where null is not allowed, which a default makes valid, gets the value null.
pub const NULL_FOR_NON_NULL_POSITION: &str = "null_variable_in_non_null_position";
/// An argument that may not be null has a default in an interface, but not in an object type that implements it.
pub const DEFAULT_ONLY_IN_INTERFACE: &str = "default_only_in_interface";
/// The same for the `if` of `@skip` and `@include`.
pub const NULL_FOR_CONDITION: &str = "null_variable_in_condition";
/// An item of a list is not an object or a list where it has to be, or an object of an impossible type.
pub const WRONG_ITEM: &str = "wrong_item";
/// A document gives null or a nullable variable to the field of a `@oneOf` input. Generated cases never do. The constant is
/// also in the message of `validity::check_document`.
pub const NULL_FOR_ONE_OF: &str = "null_for_one_of";
/// Two object types have different kinds of fields with the same key, and one of them is `__typename`. The constant is
/// also in the message of `validity::check_document`.
pub const SHAPE_OF_TYPENAME: &str = "shape_of_typename";
/// A variable of another type is an item of a list that is given for a `JSON`. The constant is also in the message of
/// `validity::check_document`.
pub const VARIABLE_IN_LIST_OF_JSON: &str = "variable_in_list_of_json";
/// A view of some scopes loses a circle of types. `tests/schemas.rs` then accepts that there is no view.
pub const LOST_CIRCLE: &str = "lost_circle";
/// An operation gives a field the key that a required field has, though it is another one.
pub const SAME_KEY: &str = "same_key";
/// There is a selective resolver, and an object fails when a field with objects is read.
pub const FAILING_FIELD_IN_SELECTIVE_RESULT: &str = "failing_field_in_selective_result";
/// There is a selective resolver, and an object from it can be asked for one field with several arguments, or with some
/// that depend on data.
pub const DIFFERENT_ARGUMENTS_IN_SELECTIVE_RESULT: &str = "different_arguments_in_selective_result";
/// There is a selective resolver, and a checker requires a field that is guarded by a checker with requirements.
pub const CHECK_WITHIN_A_CHECK: &str = "check_within_a_check";
/// There is a selective resolver, and a field requires something whose object can come from a field with the same name.
pub const REQUIREMENT_OF_FIELD_IN_ITSELF: &str = "requirement_of_field_in_itself";
/// Resolvers give references, and an object can be without any selection.
pub const REFERENCE_WITHOUT_SELECTIONS: &str = "reference_without_selections";
/// An object in a subquery can be without any selection.
pub const SUBQUERY_WITH_EMPTY_OBJECT: &str = "subquery_with_empty_object";
/// Every feature that [`super::GenConfig::excluded`] can have.
pub const EXCLUDABLE: &[&str] = &[
    NULL_FOR_NON_NULL_POSITION,
    DEFAULT_ONLY_IN_INTERFACE,
    NULL_FOR_CONDITION,
    WRONG_ITEM,
    NULL_FOR_ONE_OF,
    SHAPE_OF_TYPENAME,
    VARIABLE_IN_LIST_OF_JSON,
    LOST_CIRCLE,
    SAME_KEY,
    FAILING_FIELD_IN_SELECTIVE_RESULT,
    DIFFERENT_ARGUMENTS_IN_SELECTIVE_RESULT,
    CHECK_WITHIN_A_CHECK,
    REQUIREMENT_OF_FIELD_IN_ITSELF,
    REFERENCE_WITHOUT_SELECTIONS,
    SUBQUERY_WITH_EMPTY_OBJECT,
];

/// How to take a feature out of a case. Says whether the case had it.
type Correction = fn(&mut Case) -> bool;
/// The features that can be taken out of a finished case, in the order in which that is done.
pub const CORRECTIONS: &[(&str, Correction)] = &[
    (FAILING_FIELD_IN_SELECTIVE_RESULT, correct_failures),
    (REQUIREMENT_OF_FIELD_IN_ITSELF, correct_recursion),
    (DIFFERENT_ARGUMENTS_IN_SELECTIVE_RESULT, correct_arguments),
    (CHECK_WITHIN_A_CHECK, correct_inner_checks),
    (SAME_KEY, correct_keys),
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
/// Makes no resolver selective in such a case. Says whether there was one.
fn correct_arguments(case: &mut Case) -> bool {
    let is_changed = is_selective(case) && has_different_arguments(case);
    if is_changed {
        make_unselective(case);
    }
    is_changed
}
/// Whether a field without resolver can be there with arguments that its object was not asked for: with others than
/// somewhere else, or with a variable that has its value from another field. A variable that has its value from an
/// argument is different for each value of that argument. This only looks at names, so it can
/// also be true if the fields are on different objects.
fn has_different_arguments(case: &Case) -> bool {
    /// Adds the arguments of all fields that have any. Variables are different in each document.
    fn collect(selections: &[Selection], document: usize, fields: &mut BTreeMap<String, BTreeSet<String>>) {
        for selection in selections {
            match selection {
                Selection::Field(field) => {
                    let mut text = print_arguments(&field.arguments);
                    let mut has_variables = false;
                    field.arguments.iter().for_each(|(_, value)| value.variables(&mut |_| has_variables = true));
                    if has_variables {
                        text = format!("{text} in {document}");
                    }
                    fields.entry(field.name.clone()).or_default().insert(text);
                    collect(&field.selections, document, fields);
                }
                Selection::Inline { selections, .. } => collect(selections, document, fields),
                Selection::Spread { .. } => {}
            }
        }
    }
    let mut fields = BTreeMap::new();
    let operations = case.operation.operations.iter().map(|operation| &operation.selections);
    let fragments = case.operation.fragments.iter().map(|fragment| &fragment.selections);
    operations.chain(fragments).for_each(|selections| collect(selections, 0, &mut fields));
    let resolvers = case.resolvers.iter().map(|resolver| (&resolver.coordinate, &resolver.requires));
    let checkers = case.checkers.iter().map(|checker| (&checker.on, &checker.requires));
    let requires: Vec<_> = resolvers.chain(checkers).collect();
    for (index, (_, requires)) in requires.iter().enumerate() {
        [&requires.object, &requires.query].iter().for_each(|set| collect(set, index + 1, &mut fields));
    }
    let is_open = |document: &str| {
        let requires = document.parse::<usize>().ok().and_then(|document| requires.get(document.checked_sub(1)?));
        requires.is_some_and(|(on, it)| {
            let field = on.split_once('.').and_then(|(_, name)| fields.get(name));
            // The variables of the operation have one value, and those of a requirement can have several.
            let is_fixed = |text: &String| !text.contains(" in ") || text.ends_with(" in 0");
            let is_one = field.is_none_or(|texts| texts.len() == 1 && texts.iter().all(is_fixed));
            it.variables.iter().any(|it| matches!(it.from, VariableSource::Object(_)) || !is_one)
        })
    };
    let types = || case.schema.objects().filter(|name| !is_root(name));
    fields.iter().any(|(name, arguments)| {
        let is_data = |ty: &str| {
            let field = case.schema.field(ty, name);
            field.is_some_and(|field| !field.arguments.is_empty()) && !case.has_resolver(ty, name)
        };
        let is_known = |text: &String| !text.rsplit_once(" in ").is_some_and(|(_, document)| is_open(document));
        types().any(is_data) && (arguments.len() > 1 || !arguments.iter().all(is_known))
    })
}
/// Makes no resolver selective in such a case. Says whether there was one.
fn correct_inner_checks(case: &mut Case) -> bool {
    let is_changed = is_selective(case) && has_inner_checks(case);
    if is_changed {
        make_unselective(case);
    }
    is_changed
}
/// Whether a checker requires a field that is guarded by a checker with requirements. This only looks at the names of
/// fields.
fn has_inner_checks(case: &Case) -> bool {
    fn selects(selections: &[Selection], is_guarded: &impl Fn(&str) -> bool) -> bool {
        selections.iter().any(|selection| match selection {
            Selection::Field(field) => is_guarded(&field.name) || selects(&field.selections, is_guarded),
            Selection::Inline { selections, .. } => selects(selections, is_guarded),
            Selection::Spread { .. } => false,
        })
    }
    let checkers = || case.checkers.iter().filter(|checker| !checker.requires.is_empty());
    let is_guarded = |name: &str| {
        let leads_to = |ty: &str| {
            let mut fields = case.schema.types.iter().filter_map(|parent| case.schema.field(&parent.name, name));
            fields.any(|field| case.schema.is_possible(field.ty.name(), ty))
        };
        checkers().any(|checker| checker.on.split_once('.').map_or_else(|| leads_to(&checker.on), |on| on.1 == name))
    };
    checkers().any(|it| selects(&it.requires.object, &is_guarded) || selects(&it.requires.query, &is_guarded))
}
fn make_unselective(case: &mut Case) {
    case.resolvers.iter_mut().for_each(|resolver| resolver.is_selective = false);
    case.nodes.iter_mut().for_each(|node| node.is_selective = false);
}
fn is_selective(case: &Case) -> bool {
    case.resolvers.iter().any(|resolver| resolver.is_selective) || case.nodes.iter().any(|node| node.is_selective)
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
