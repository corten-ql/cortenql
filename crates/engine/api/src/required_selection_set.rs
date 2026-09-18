// Draft only. Source core/engine/api/src/main/kotlin/viaduct/engine/api/RequiredSelectionSet.kt
use std::collections::{HashMap, HashSet};
use crate::query_plan_execution_condition::QueryPlanExecutionCondition;
use vd_shared_graphql::parsed_selections::ParsedSelections;

// Kotlin line 9
pub struct RequiredSelectionSet {
    pub selections: ParsedSelections,
    pub variables_resolvers: Vec<VariablesResolver>,
    pub for_checker: bool,
    pub attribution: Option<ExecutionAttribution>,
    pub execution_condition: QueryPlanExecutionCondition,
    pub id: Id,
}

impl RequiredSelectionSet {
    pub fn new(selections: ParsedSelections, variables_resolvers: Vec<VariablesResolver>, for_checker: bool, attribution: Option<ExecutionAttribution>, execution_condition: QueryPlanExecutionCondition) -> Self {
        Self { selections, variables_resolvers, for_checker, attribution, execution_condition, id: Id::new() }
    }
}

pub struct RequiredSelectionSet_Id {

}

impl RequiredSelectionSet_Id {
    pub fn new() -> Self {
        Self {  }
    }
}

// Kotlin line 36
pub struct UnboundVariablesException {
    pub selections: ParsedSelections,
    pub missing: HashSet<String>,
    pub message: String,
}

impl UnboundVariablesException {
    pub fn new(selections: ParsedSelections, missing: HashSet<String>) -> Self {
        Self { selections, missing, message: todo!("derive property at Kotlin line 44") }
    }
}
