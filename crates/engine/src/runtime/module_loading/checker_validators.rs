//! Validates the access checkers.
//!
//! These rules look at one checker at a time, with the field or type that it guards.
use std::collections::{BTreeSet, HashSet};

use apollo_compiler::ast::{FieldDefinition, OperationType, Selection};
use apollo_compiler::collections::IndexSet;
use apollo_compiler::schema::ExtendedType;
use apollo_compiler::Name;
use cortenql_errors::error::Error;
use cortenql_graphql::extensions::is_parent_field;
use cortenql_graphql::parsed_selections::{FragmentDefinitions, ParsedSelections};

use super::{has_mutation_fields, query_type_name, TypeOrFieldCoordinate};
use crate::api::checker_executor::CheckerExecutor;
use crate::api::engine_schema::EngineSchema;
use crate::api::errors::GraphQLBuildError;
use crate::api::required_selection_set::RequiredSelectionSet;

/// Names the checker in error messages, like `Field checker for Type.field`.
fn describe(coordinate: &TypeOrFieldCoordinate) -> String {
    let kind = if coordinate.field_name.is_some() { "Field" } else { "Type" };
    format!("{kind} checker for {coordinate}")
}

/// Required selections must be on the type of the checker, or the type of its field, or on the
/// query type.
pub fn validate_checker_selection_types(
    schema: &EngineSchema,
    coordinate: &TypeOrFieldCoordinate,
    executor: &dyn CheckerExecutor,
) -> Result<(), Error> {
    let type_name = &coordinate.type_name;
    let query = query_type_name(schema);
    let required = executor.required_selection_sets().values().flatten();
    let types = required.map(|required| required.selections.type_name.as_str());
    let mismatches: IndexSet<_> = types.filter(|actual| actual != type_name && *actual != query).collect();
    if mismatches.is_empty() {
        return Ok(());
    }
    Err(GraphQLBuildError::because(format!(
        "{} has selection types ([{}]) that do not match object type ({type_name}) or root query type.",
        describe(coordinate),
        mismatches.into_iter().collect::<Vec<_>>().join(", ")
    ))
    .into())
}

/// The checker of a mutation or a subscription must not require fields of the object that has the field.
///
/// That object has no data. Its other fields are mutations and subscriptions, and they would run for the check.
pub fn validate_checker_runs_nothing(
    schema: &EngineSchema,
    coordinate: &TypeOrFieldCoordinate,
    executor: &dyn CheckerExecutor,
) -> Result<(), Error> {
    let subscription = schema.schema().root_operation(OperationType::Subscription);
    for required in executor.required_selection_sets().values().flatten() {
        let type_name = &required.selections.type_name;
        if has_mutation_fields(schema, type_name) || subscription.is_some_and(|name| name == type_name.as_str()) {
            return Err(GraphQLBuildError::because(format!(
                "{} requires fields of {type_name}, which would run them. It can use its arguments, services and the \
                 request.",
                describe(coordinate)
            ))
            .into());
        }
    }
    Ok(())
}

/// A checker must not require a field with `@parent`, at any depth.
///
/// Looks at the selections that variables require, too.
pub fn validate_checker_selects_no_parent_fields(
    schema: &EngineSchema,
    coordinate: &TypeOrFieldCoordinate,
    executor: &dyn CheckerExecutor,
) -> Result<(), Error> {
    let mut violations = Vec::new();
    for (key, required) in executor.required_selection_sets() {
        let mut found = BTreeSet::new();
        if let Some(required) = required {
            collect_from_required(schema, required, &mut found);
        }
        if !found.is_empty() {
            violations.push(format!("{key}: [{}]", found.into_iter().collect::<Vec<_>>().join(", ")));
        }
    }
    if violations.is_empty() {
        return Ok(());
    }
    Err(GraphQLBuildError::because(format!(
        "{} selects @parent fields ({}). Access checkers may not read @parent fields.",
        describe(coordinate),
        violations.join("; ")
    ))
    .into())
}

/// Adds the `@parent` fields that `required` or the selections of its variables select, as `Type.field`.
fn collect_from_required(schema: &EngineSchema, required: &RequiredSelectionSet, found: &mut BTreeSet<String>) {
    let ParsedSelections { type_name, selections, fragments } = &required.selections;
    let mut finder = ParentFieldFinder { schema, fragments, visited: HashSet::new(), found };
    finder.selections_on(type_name, selections);
    for nested in required.variables_resolvers.iter().filter_map(|resolver| resolver.required_selection_set()) {
        collect_from_required(schema, nested, found);
    }
}

/// Walks selections and records the fields that have `@parent`.
///
/// Skips what does not exist in the schema, which another validator reports.
struct ParentFieldFinder<'a, 'f> {
    /// Where the field definitions are looked up.
    schema: &'a EngineSchema,
    /// The fragments that the selections can spread.
    fragments: &'a FragmentDefinitions,
    /// The fragments that were walked already.
    visited: HashSet<&'a Name>,
    /// The result, as `Type.field`.
    found: &'f mut BTreeSet<String>,
}
impl<'a> ParentFieldFinder<'a, '_> {
    /// Walks the selections on `type_name`, through fields, inline fragments and fragment spreads.
    fn selections_on(&mut self, type_name: &str, selections: &'a [Selection]) {
        let Some((type_name, type_definition)) = self.schema.schema().types.get_key_value(type_name) else { return };
        if !(type_definition.is_object() || type_definition.is_interface() || type_definition.is_union()) {
            return;
        }
        for selection in selections {
            match selection {
                Selection::Field(field) => {
                    let Some(definition) = field_definition(type_definition, &field.name) else { continue };
                    if is_parent_field(definition) {
                        self.found.insert(format!("{type_name}.{}", field.name));
                    }
                    self.selections_on(definition.ty.inner_named_type(), &field.selection_set);
                }
                Selection::InlineFragment(fragment) => {
                    let condition = fragment.type_condition.as_ref().unwrap_or(type_name);
                    self.selections_on(condition, &fragment.selection_set);
                }
                Selection::FragmentSpread(spread) => {
                    let Some(fragment) = self.fragments.get(&spread.fragment_name) else { continue };
                    if self.visited.insert(&spread.fragment_name) {
                        self.selections_on(&fragment.type_condition, &fragment.selection_set);
                    }
                }
            }
        }
    }
}

/// The definition of a field of an object or interface type.
fn field_definition<'a>(type_definition: &'a ExtendedType, field: &str) -> Option<&'a FieldDefinition> {
    let fields = match type_definition {
        ExtendedType::Object(object) => &object.fields,
        ExtendedType::Interface(interface) => &interface.fields,
        _ => return None,
    };
    fields.get(field).map(|field| &***field)
}

/// A field with `@parent` must not have a checker. Type checkers are not affected.
pub fn validate_checker_is_not_on_parent_field(
    schema: &EngineSchema,
    coordinate: &TypeOrFieldCoordinate,
) -> Result<(), Error> {
    let Some(field) = &coordinate.field_name else { return Ok(()) };
    let object = schema.schema().get_object(&coordinate.type_name);
    if object.and_then(|object| object.fields.get(field.as_str())).is_some_and(|field| is_parent_field(field)) {
        return Err(GraphQLBuildError::because(format!(
            "{} is registered on a @parent field. Access checkers may not be registered on @parent fields.",
            describe(coordinate)
        ))
        .into());
    }
    Ok(())
}
