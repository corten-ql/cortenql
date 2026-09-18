// Draft only. Source core/engine/api/src/main/kotlin/viaduct/engine/runtime/QueryPlanExecutionCondition.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 5
pub trait QueryPlanExecutionCondition {
    fn should_execute(&self, env: Option<DataFetchingEnvironment>) -> bool;
}

pub struct QueryPlanExecutionCondition_Companion {
    pub always_execute: Inferred,
}

impl QueryPlanExecutionCondition_Companion {
    pub fn new() -> Self {
        Self { always_execute: todo!("translate CallExpression at Kotlin line 26") }
    }
}
