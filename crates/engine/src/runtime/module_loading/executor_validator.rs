//! Validates the executors of a dispatcher registry.
//!
//! [`validate_executors`] goes over all resolvers and checkers, and calls the rules for each of them.
use std::collections::HashSet;
use std::sync::Arc;

use apollo_compiler::collections::IndexMap;
use cortenql_errors::error::Error;

use super::checker_validators::{
    validate_checker_is_not_on_parent_field, validate_checker_runs_nothing, validate_checker_selection_types,
    validate_checker_selects_no_parent_fields,
};
use super::required_selections_validators::{validate_acyclic, validate_against_schema, validate_no_defer};
use super::resolver_validators::{validate_mutation_is_not_selective, validate_resolver_selection_types};
use super::variable_validators::{
    validate_conditions_use_no_fields, validate_declared_types, validate_variables_from_arguments,
    validate_variables_from_fields, validate_variables_have_one_type,
};
use super::TypeOrFieldCoordinate;
use crate::api::checker_executor::CheckerExecutor;
use crate::api::coordinate::Coordinate;
use crate::api::engine_schema::EngineSchema;
use crate::api::field_resolver_executor::FieldResolverExecutor;
use crate::api::required_selection_set::RequiredSelectionSet;
use crate::runtime::resolvers::dispatcher::RequiredSelectionSetRegistry;

/// What was loaded for a schema. Node resolvers are not here, because there is no rule for them.
pub struct LoadedExecutors<'a> {
    /// The field resolvers by coordinate.
    pub field_resolvers: &'a IndexMap<Coordinate, Arc<dyn FieldResolverExecutor>>,
    /// The checkers of fields by coordinate.
    pub field_checkers: &'a IndexMap<Coordinate, Arc<dyn CheckerExecutor>>,
    /// The checkers of types by name.
    pub type_checkers: &'a IndexMap<String, Arc<dyn CheckerExecutor>>,
    /// Finds what any resolver or checker requires, to follow dependencies.
    pub registry: &'a dyn RequiredSelectionSetRegistry,
}

/// What is required at a coordinate: by the resolver and checker of a field, or by the checker of a type.
pub(super) fn required_at(
    registry: &dyn RequiredSelectionSetRegistry,
    coordinate: &TypeOrFieldCoordinate,
) -> Vec<Arc<RequiredSelectionSet>> {
    match &coordinate.field_name {
        Some(field_name) => registry.for_field(&coordinate.type_name, field_name),
        None => registry.for_type_checker(&coordinate.type_name),
    }
}

/// Validates field checkers, then type checkers and field resolvers, each with what it requires.
///
/// Stops at the first failure.
pub fn validate_executors(schema: &EngineSchema, executors: &LoadedExecutors) -> Result<(), Error> {
    let required = |coordinate: &TypeOrFieldCoordinate| validate_required(schema, coordinate, executors.registry);
    let requires_selections =
        |executor: &Arc<dyn CheckerExecutor>| executor.required_selection_sets().values().any(Option::is_some);

    // The required selections of a field are those of its checker and its resolver together.
    let mut validated = HashSet::new();
    for (coordinate, executor) in executors.field_checkers {
        let field = TypeOrFieldCoordinate::field(&coordinate.type_name, &coordinate.field_name);
        validate_checker(schema, &field, &**executor)?;
        if requires_selections(executor) && validated.insert(coordinate) {
            required(&field)?;
        }
    }
    for (type_name, executor) in executors.type_checkers {
        let coordinate = TypeOrFieldCoordinate::of_type(type_name);
        validate_checker(schema, &coordinate, &**executor)?;
        if requires_selections(executor) {
            required(&coordinate)?;
        }
    }
    for (coordinate, executor) in executors.field_resolvers {
        validate_resolver_selection_types(schema, coordinate, &**executor)?;
        validate_mutation_is_not_selective(schema, coordinate, &**executor)?;
        if executor.has_required_selection_sets() && validated.insert(coordinate) {
            required(&TypeOrFieldCoordinate::field(&coordinate.type_name, &coordinate.field_name))?;
        }
    }
    Ok(())
}

/// All rules for the checker of a field or a type.
fn validate_checker(
    schema: &EngineSchema,
    coordinate: &TypeOrFieldCoordinate,
    executor: &dyn CheckerExecutor,
) -> Result<(), Error> {
    validate_checker_selection_types(schema, coordinate, executor)?;
    validate_checker_runs_nothing(schema, coordinate, executor)?;
    validate_checker_selects_no_parent_fields(schema, coordinate, executor)?;
    validate_checker_is_not_on_parent_field(schema, coordinate)
}

/// All rules for what the resolver and the checker at a coordinate require.
fn validate_required(
    schema: &EngineSchema,
    coordinate: &TypeOrFieldCoordinate,
    registry: &dyn RequiredSelectionSetRegistry,
) -> Result<(), Error> {
    let all = required_at(registry, coordinate);
    validate_no_defer(coordinate, &all)?;
    validate_against_schema(schema, coordinate, &all)?;
    validate_acyclic(schema, coordinate, registry)?;
    validate_variables_from_arguments(schema, coordinate, &all)?;
    validate_variables_from_fields(schema, coordinate, &all)?;
    validate_variables_have_one_type(schema, coordinate, &all)?;
    validate_conditions_use_no_fields(coordinate, &all)?;
    validate_declared_types(schema, coordinate, &all)
}
