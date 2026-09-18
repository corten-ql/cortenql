// Draft only. Source core/engine/runtime/src/main/kotlin/viaduct/engine/runtime/execution/QueryPlanIndex.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::required_selection_set::RequiredSelectionSet;

// Kotlin line 5
pub type QueryPlanIndex = Index<Id, QueryPlan>;

// Kotlin line 11
pub fn add(receiver: Builder<Id, QueryPlan>, plan: QueryPlan) -> Builder<Id, QueryPlan> { add(plan.index) }

// Kotlin line 13
pub fn add_all(receiver: Builder<Id, QueryPlan>, plans: Vec<QueryPlan>) -> Builder<Id, QueryPlan> {
    todo!("translate ForExpression at Kotlin line 14");
    return self;
}

// Kotlin line 20
pub fn flatten_index(receiver: Vec<QueryPlan>) -> QueryPlanIndex { Index::Builder::new()::add_all(self)::build() }
