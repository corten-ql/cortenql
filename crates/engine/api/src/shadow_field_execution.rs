// Draft only. Source core/engine/api/src/main/kotlin/viaduct/engine/api/spi/ShadowFieldExecution.kt
use std::collections::{HashMap, HashSet};
use vd_shared_apiannotations::internal_api::InternalApi;

// Kotlin line 6
#[derive(Debug, Clone, PartialEq)]
pub struct ShadowFieldExecutionResults {
    pub production: Outcome,
    pub shadow: Outcome,
}

impl ShadowFieldExecutionResults {
    pub fn new(production: Outcome, shadow: Outcome) -> Self {
        Self { production, shadow }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct ShadowFieldExecutionResults_Outcome {
    pub raw_value: Result<Option<KotlinAny>>,
    pub graphql_errors: Vec<GraphQLError>,
}

impl ShadowFieldExecutionResults_Outcome {
    pub fn new(raw_value: Result<Option<KotlinAny>>, graphql_errors: Vec<GraphQLError>) -> Self {
        Self { raw_value, graphql_errors }
    }
}

// Kotlin line 32
pub trait ShadowFieldExecutionComparison {
    fn compare(&self, results: ShadowFieldExecutionResults);
}

pub struct ShadowFieldExecutionComparison_Companion {

}

impl ShadowFieldExecutionComparison_Companion {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn combine(&self, comparisons: Vec<ShadowFieldExecutionComparison>) -> Option<ShadowFieldExecutionComparison> {
        let callbacks = comparisons.to_list();
        if callbacks.is_empty() {
            return None;
        };
        if callbacks.len() == 1 {
            return callbacks.single();
        };
        return todo!("translate CallExpression at Kotlin line 57");
    }
}
