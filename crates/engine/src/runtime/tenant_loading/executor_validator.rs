//! Validates the executors of a dispatcher registry.
use std::collections::HashSet;
use std::sync::Arc;

use apollo_compiler::collections::IndexMap;
use viaduct_errors::throwable::Throwable;

use super::checker_validators::{
    CheckerSelectionSetsAreProperlyTyped, CheckerSelectionSetsDoNotSelectParentFields, CheckersAreNotOnParentFields,
};
use super::required_selections_validators::{
    RequiredSelectionsAreAcyclic, RequiredSelectionsAreSchematicallyValid, RequiredSelectionsDoNotUseDefer,
};
use super::resolver_validators::{ResolverSelectionSetsAreProperlyTyped, SelectiveResolverNotAllowedOnMutations};
use super::validator::{Unvalidated, Validator};
use super::variable_validators::{
    FromArgumentVariablesHaveValidPaths, FromFieldVariablesAreNotConditions, FromFieldVariablesHaveValidPaths,
};
use super::TypeOrFieldCoordinate;
use crate::api::checker_executor::CheckerExecutor;
use crate::api::coordinate::Coordinate;
use crate::api::engine_schema::EngineSchema;
use crate::api::field_resolver_executor::FieldResolverExecutor;
use crate::api::node_resolver_executor::NodeResolverExecutor;
use crate::api::required_selection_set::RequiredSelectionSet;
use crate::runtime::resolvers::dispatcher::RequiredSelectionSetRegistry;

pub struct ExecutorValidatorContext {
    pub field_resolver_executors: IndexMap<Coordinate, Arc<dyn FieldResolverExecutor>>,
    pub node_resolver_executors: IndexMap<String, Arc<dyn NodeResolverExecutor>>,
    pub field_checker_executors: IndexMap<Coordinate, Arc<dyn CheckerExecutor>>,
    pub type_checker_executors: IndexMap<String, Arc<dyn CheckerExecutor>>,
    pub required_selection_set_registry: Arc<dyn RequiredSelectionSetRegistry>,
}

pub struct NodeResolverExecutorValidationCtx {
    pub type_name: String,
    pub executor: Arc<dyn NodeResolverExecutor>,
}

pub struct FieldResolverExecutorValidationCtx {
    pub coordinate: Coordinate,
    pub executor: Arc<dyn FieldResolverExecutor>,
}

pub struct RequiredSelectionsValidationCtx {
    pub coordinate: TypeOrFieldCoordinate,
    pub registry: Arc<dyn RequiredSelectionSetRegistry>,
}
impl RequiredSelectionsValidationCtx {
    /// All that the resolver and the checker of the field, or the checker of the type, require.
    pub fn required_selection_sets(&self) -> Vec<Arc<RequiredSelectionSet>> {
        required_at(&*self.registry, &self.coordinate)
    }
}
pub(super) fn required_at(
    registry: &dyn RequiredSelectionSetRegistry,
    coordinate: &TypeOrFieldCoordinate,
) -> Vec<Arc<RequiredSelectionSet>> {
    match &coordinate.field_name {
        Some(field_name) => registry.for_field(&coordinate.type_name, field_name),
        None => registry.for_type_checker(&coordinate.type_name),
    }
}

pub struct CheckerExecutorValidationCtx {
    pub coordinate: TypeOrFieldCoordinate,
    pub executor: Arc<dyn CheckerExecutor>,
}
impl CheckerExecutorValidationCtx {
    pub fn checker_description(&self) -> String {
        let kind = if self.coordinate.field_name.is_some() { "Field" } else { "Type" };
        format!("{kind} checker for {}", self.coordinate)
    }
}

pub struct ExecutorValidator {
    pub node_resolvers: Arc<dyn Validator<NodeResolverExecutorValidationCtx>>,
    pub field_resolvers: Arc<dyn Validator<FieldResolverExecutorValidationCtx>>,
    pub required_selections: Arc<dyn Validator<RequiredSelectionsValidationCtx>>,
    pub checkers: Arc<dyn Validator<CheckerExecutorValidationCtx>>,
}
impl ExecutorValidator {
    /// With all validations.
    pub fn new(schema: &EngineSchema) -> Self {
        let schema = || schema.clone();
        let field_resolvers: Vec<Arc<dyn Validator<FieldResolverExecutorValidationCtx>>> = vec![
            Arc::new(ResolverSelectionSetsAreProperlyTyped::new(schema())),
            Arc::new(SelectiveResolverNotAllowedOnMutations::new(schema())),
        ];
        let required_selections: Vec<Arc<dyn Validator<RequiredSelectionsValidationCtx>>> = vec![
            Arc::new(RequiredSelectionsDoNotUseDefer),
            Arc::new(RequiredSelectionsAreSchematicallyValid::new(schema())),
            Arc::new(RequiredSelectionsAreAcyclic::new(schema())),
            Arc::new(FromArgumentVariablesHaveValidPaths::new(schema())),
            Arc::new(FromFieldVariablesHaveValidPaths::new(schema())),
            Arc::new(FromFieldVariablesAreNotConditions),
        ];
        let checkers: Vec<Arc<dyn Validator<CheckerExecutorValidationCtx>>> = vec![
            Arc::new(CheckerSelectionSetsAreProperlyTyped::new(schema())),
            Arc::new(CheckerSelectionSetsDoNotSelectParentFields::new(schema())),
            Arc::new(CheckersAreNotOnParentFields::new(schema())),
        ];
        Self {
            node_resolvers: Arc::new(Unvalidated),
            field_resolvers: Arc::new(field_resolvers),
            required_selections: Arc::new(required_selections),
            checkers: Arc::new(checkers),
        }
    }
}
impl Validator<ExecutorValidatorContext> for ExecutorValidator {
    fn validate(&self, context: &ExecutorValidatorContext) -> Result<(), Throwable> {
        for (type_name, executor) in &context.node_resolver_executors {
            let (type_name, executor) = (type_name.clone(), executor.clone());
            self.node_resolvers.validate(&NodeResolverExecutorValidationCtx { type_name, executor })?;
        }
        let required_selections = |coordinate: TypeOrFieldCoordinate| {
            let registry = context.required_selection_set_registry.clone();
            self.required_selections.validate(&RequiredSelectionsValidationCtx { coordinate, registry })
        };
        let checker = |coordinate: TypeOrFieldCoordinate, executor: &Arc<dyn CheckerExecutor>| {
            self.checkers.validate(&CheckerExecutorValidationCtx { coordinate, executor: executor.clone() })
        };
        let requires_selections =
            |executor: &Arc<dyn CheckerExecutor>| executor.required_selection_sets().values().any(Option::is_some);

        // The required selections of a field are those of its checker and its resolver together.
        let mut validated = HashSet::new();
        for (coordinate, executor) in &context.field_checker_executors {
            let field = TypeOrFieldCoordinate::field(&coordinate.0, &coordinate.1);
            checker(field.clone(), executor)?;
            if requires_selections(executor) && validated.insert(coordinate) {
                required_selections(field)?;
            }
        }
        for (type_name, executor) in &context.type_checker_executors {
            checker(TypeOrFieldCoordinate::of_type(type_name), executor)?;
            if requires_selections(executor) {
                required_selections(TypeOrFieldCoordinate::of_type(type_name))?;
            }
        }
        for (coordinate, executor) in &context.field_resolver_executors {
            let resolver = FieldResolverExecutorValidationCtx {
                coordinate: coordinate.clone(),
                executor: executor.clone(),
            };
            self.field_resolvers.validate(&resolver)?;
            if executor.has_required_selection_sets() && validated.insert(coordinate) {
                required_selections(TypeOrFieldCoordinate::field(&coordinate.0, &coordinate.1))?;
            }
        }
        Ok(())
    }
}
