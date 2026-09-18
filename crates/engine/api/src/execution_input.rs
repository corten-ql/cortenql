// Draft only. Source core/engine/api/src/main/kotlin/viaduct/engine/api/ExecutionInput.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 5
#[derive(Debug, Clone, PartialEq)]
pub struct ExecutionInput {
    pub operation_text: String,
    pub operation_name: Option<String>,
    pub operation_id: String,
    pub variables: HashMap<String, Option<KotlinAny>>,
    pub execution_id: String,
    pub request_context: Option<KotlinAny>,
}

impl ExecutionInput {
    pub fn new(operation_text: String, operation_name: Option<String>, operation_id: String, variables: HashMap<String, Option<KotlinAny>>, execution_id: String, request_context: Option<KotlinAny>) -> Self {
        Self { operation_text, operation_name, operation_id, variables, execution_id, request_context }
    }
}
