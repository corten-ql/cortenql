//! Validates the executors of a dispatcher registry.
//!
//! [`ExecutorValidator`] goes over everything in an [`ExecutorValidatorContext`] and hands each part, in its own
//! small context, to the validator for that kind of part.
use std::collections::HashSet;
use std::sync::Arc;

use apollo_compiler::collections::IndexMap;
use cortenql_errors::throwable::Throwable;

use super::checker_validators::{
    CheckerSelectionSetsAreProperlyTyped, CheckerSelectionSetsDoNotSelectParentFields, CheckersAreNotOnParentFields,
};
use super::required_selections_validators::{
    RequiredSelectionsAreAcyclic, RequiredSelectionsAreSchematicallyValid, RequiredSelectionsDoNotUseDefer,
};
use super::resolver_validators::{ResolverSelectionSetsAreProperlyTyped, SelectiveResolverNotAllowedOnMutations};
use super::validator::{Unvalidated, Validator};
use super::variable_validators::{
    DeclaredTypesFitTheirUsages, FromArgumentVariablesHaveValidPaths, FromFieldVariablesAreNotConditions,
    FromFieldVariablesHaveValidPaths, VariablesHaveOneType,
};
use super::TypeOrFieldCoordinate;
use crate::api::checker_executor::CheckerExecutor;
use crate::api::coordinate::Coordinate;
use crate::api::engine_schema::EngineSchema;
use crate::api::field_resolver_executor::FieldResolverExecutor;
use crate::api::node_resolver_executor::NodeResolverExecutor;
use crate::api::required_selection_set::RequiredSelectionSet;
use crate::runtime::resolvers::dispatcher::RequiredSelectionSetRegistry;

/// Everything that was loaded for a schema.
pub struct ExecutorValidatorContext {
    /// The field resolvers by coordinate.
    pub field_resolver_executors: IndexMap<Coordinate, Arc<dyn FieldResolverExecutor>>,
    /// The node resolvers by the name of their type.
    pub node_resolver_executors: IndexMap<String, Arc<dyn NodeResolverExecutor>>,
    /// The checkers of fields by coordinate.
    pub field_checker_executors: IndexMap<Coordinate, Arc<dyn CheckerExecutor>>,
    /// The checkers of types by name.
    pub type_checker_executors: IndexMap<String, Arc<dyn CheckerExecutor>>,
    /// Finds what any resolver or checker requires, to follow dependencies.
    pub required_selection_set_registry: Arc<dyn RequiredSelectionSetRegistry>,
}

/// One node resolver to validate.
pub struct NodeResolverExecutorValidationCtx {
    /// The node type that it resolves.
    pub type_name: String,
    /// The resolver.
    pub executor: Arc<dyn NodeResolverExecutor>,
}

/// One field resolver to validate.
pub struct FieldResolverExecutorValidationCtx {
    /// The field that it resolves.
    pub coordinate: Coordinate,
    /// The resolver.
    pub executor: Arc<dyn FieldResolverExecutor>,
}

/// The required selections at one coordinate to validate.
pub struct RequiredSelectionsValidationCtx {
    /// The field or type whose resolver and checker are looked at.
    pub coordinate: TypeOrFieldCoordinate,
    /// Finds the required selections here, and at the coordinates that they select.
    pub registry: Arc<dyn RequiredSelectionSetRegistry>,
}
impl RequiredSelectionsValidationCtx {
    /// All that the resolver and the checker of the field, or the checker of the type, require.
    pub fn required_selection_sets(&self) -> Vec<Arc<RequiredSelectionSet>> {
        required_at(&*self.registry, &self.coordinate)
    }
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

/// One checker to validate.
pub struct CheckerExecutorValidationCtx {
    /// The field or type that it guards.
    pub coordinate: TypeOrFieldCoordinate,
    /// The checker.
    pub executor: Arc<dyn CheckerExecutor>,
}
impl CheckerExecutorValidationCtx {
    /// Names the checker in error messages, like `Field checker for Type.field`.
    pub fn checker_description(&self) -> String {
        let kind = if self.coordinate.field_name.is_some() { "Field" } else { "Type" };
        format!("{kind} checker for {}", self.coordinate)
    }
}

/// Validates everything in an `ExecutorValidatorContext`, one part at a time.
pub struct ExecutorValidator {
    /// For each node resolver.
    pub node_resolvers: Arc<dyn Validator<NodeResolverExecutorValidationCtx>>,
    /// For each field resolver.
    pub field_resolvers: Arc<dyn Validator<FieldResolverExecutorValidationCtx>>,
    /// For each coordinate whose resolver or checker requires selections. A field is validated once.
    pub required_selections: Arc<dyn Validator<RequiredSelectionsValidationCtx>>,
    /// For each checker of a field or a type.
    pub checkers: Arc<dyn Validator<CheckerExecutorValidationCtx>>,
}
impl ExecutorValidator {
    /// With all validations of this group. Node resolvers have none.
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
            Arc::new(VariablesHaveOneType::new(schema())),
            Arc::new(FromFieldVariablesAreNotConditions),
            Arc::new(DeclaredTypesFitTheirUsages::new(schema())),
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
    /// Validates node resolvers, then field checkers, type checkers and field resolvers, each with what it requires.
    ///
    /// Stops at the first failure.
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
            let resolver =
                FieldResolverExecutorValidationCtx { coordinate: coordinate.clone(), executor: executor.clone() };
            self.field_resolvers.validate(&resolver)?;
            if executor.has_required_selection_sets() && validated.insert(coordinate) {
                required_selections(TypeOrFieldCoordinate::field(&coordinate.0, &coordinate.1))?;
            }
        }
        Ok(())
    }
}
