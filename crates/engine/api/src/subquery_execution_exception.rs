// Draft only. Source core/engine/api/src/main/kotlin/viaduct/engine/api/SubqueryExecutionException.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 3
pub struct SubqueryExecutionException {
    pub message: String,
    pub cause: Option<KotlinError>,
}

impl SubqueryExecutionException {
    pub fn new(message: String, cause: Option<KotlinError>) -> Self {
        Self { message, cause }
    }
}

pub struct SubqueryExecutionException_Companion {

}

impl SubqueryExecutionException_Companion {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn query_plan_build_failed(&self, cause: KotlinError) -> SubqueryExecutionException { SubqueryExecutionException::new("Failed to build QueryPlan for subquery execution".to_owned(), cause) }

    pub fn field_resolution_failed(&self, cause: KotlinError) -> SubqueryExecutionException { SubqueryExecutionException::new("Failed to resolve fields during subquery execution".to_owned(), cause) }

    pub fn invalid_execution_handle(&self) -> SubqueryExecutionException { SubqueryExecutionException::new("ExecutionHandle does not contain valid ExecutionParameters for subquery execution".to_owned()) }
}
