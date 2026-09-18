// Draft only. Source core/engine/runtime/src/main/kotlin/viaduct/engine/runtime/tenantloading/ExecutorValidator.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::coordinate::Coordinate;
use vd_engine_api::engine_schema::EngineSchema;
use vd_engine_api::checker_executor::CheckerExecutor;
use vd_engine_api::field_resolver_executor::FieldResolverExecutor;
use vd_engine_api::node_resolver_executor::NodeResolverExecutor;
use crate::dispatcher_registry::DispatcherRegistry;
use crate::required_selection_set_registry::RequiredSelectionSetRegistry;
use crate::validator::Validator;

// Kotlin line 13
pub struct ExecutorValidator {
    node_resolver_validator: Validator<NodeResolverExecutorValidationCtx>,
    field_resolver_executor_validator: Validator<FieldResolverExecutorValidationCtx>,
    required_selections_validator: Validator<RequiredSelectionsValidationCtx>,
    checker_executor_validator: Validator<CheckerExecutorValidationCtx>,
}

impl ExecutorValidator {
    pub fn new(node_resolver_validator: Validator<NodeResolverExecutorValidationCtx>, field_resolver_executor_validator: Validator<FieldResolverExecutorValidationCtx>, required_selections_validator: Validator<RequiredSelectionsValidationCtx>, checker_executor_validator: Validator<CheckerExecutorValidationCtx>) -> Self {
        Self { node_resolver_validator, field_resolver_executor_validator, required_selections_validator, checker_executor_validator }
    }

    pub fn validate(&self, ctx: ExecutorValidatorContext) {
        ctx.node_resolver_executors.todo!("translate CallExpression at Kotlin line 44");
        let rss_validated_coords = HashSet::new();
        ctx.field_checker_executors.todo!("translate CallExpression at Kotlin line 51");
        ctx.type_checker_executors.todo!("translate CallExpression at Kotlin line 68");
        ctx.field_resolver_executors.todo!("translate CallExpression at Kotlin line 83");
    }
}

// Kotlin line 102
#[derive(Debug, Clone, PartialEq)]
pub struct ExecutorValidatorContext {
    pub field_resolver_executors: HashMap<Coordinate, FieldResolverExecutor>,
    pub node_resolver_executors: HashMap<String, NodeResolverExecutor>,
    pub field_checker_executors: HashMap<Coordinate, CheckerExecutor>,
    pub type_checker_executors: HashMap<String, CheckerExecutor>,
    pub required_selection_set_registry: RequiredSelectionSetRegistry,
}

impl ExecutorValidatorContext {
    pub fn new(field_resolver_executors: HashMap<Coordinate, FieldResolverExecutor>, node_resolver_executors: HashMap<String, NodeResolverExecutor>, field_checker_executors: HashMap<Coordinate, CheckerExecutor>, type_checker_executors: HashMap<String, CheckerExecutor>, required_selection_set_registry: RequiredSelectionSetRegistry) -> Self {
        Self { field_resolver_executors, node_resolver_executors, field_checker_executors, type_checker_executors, required_selection_set_registry }
    }
}

// Kotlin line 110
#[derive(Debug, Clone, PartialEq)]
pub struct NodeResolverExecutorValidationCtx {
    pub type_name: String,
    pub executor: NodeResolverExecutor,
}

impl NodeResolverExecutorValidationCtx {
    pub fn new(type_name: String, executor: NodeResolverExecutor) -> Self {
        Self { type_name, executor }
    }
}

// Kotlin line 115
#[derive(Debug, Clone, PartialEq)]
pub struct FieldResolverExecutorValidationCtx {
    pub coord: Coordinate,
    pub executor: FieldResolverExecutor,
}

impl FieldResolverExecutorValidationCtx {
    pub fn new(coord: Coordinate, executor: FieldResolverExecutor) -> Self {
        Self { coord, executor }
    }
}

// Kotlin line 120
#[derive(Debug, Clone, PartialEq)]
pub struct RequiredSelectionsValidationCtx {
    pub type_name: String,
    pub field_name: Option<String>,
    pub required_selection_set_registry: RequiredSelectionSetRegistry,
}

impl RequiredSelectionsValidationCtx {
    pub fn new(type_name: String, field_name: Option<String>, required_selection_set_registry: RequiredSelectionSetRegistry) -> Self {
        Self { type_name, field_name, required_selection_set_registry }
    }
}

// Kotlin line 126
#[derive(Debug, Clone, PartialEq)]
pub struct CheckerExecutorValidationCtx {
    pub type_name: String,
    pub executor: CheckerExecutor,
    pub field_name: Option<String>,
    pub checker_description: String,
}

impl CheckerExecutorValidationCtx {
    pub fn new(type_name: String, executor: CheckerExecutor, field_name: Option<String>) -> Self {
        Self { type_name, executor, field_name, checker_description: todo!("derive property at Kotlin line 131") }
    }
}

// Kotlin line 135
pub type TypeOrFieldCoordinate = (String, Option<String>);
