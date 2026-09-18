// Draft only. Source core/service/api/src/main/kotlin/viaduct/service/api/ExecutionInput.kt
use std::collections::{HashMap, HashSet};
use vd_shared_apiannotations::stable_api::StableApi;

// Kotlin line 6
pub trait ExecutionInput {
    fn operation_text(&self) -> String;
    fn operation_name(&self) -> Option<String>;
    fn operation_id(&self) -> String;
    fn variables(&self) -> HashMap<String, Option<KotlinAny>>;
    fn execution_id(&self) -> String;
    fn request_context(&self) -> Option<KotlinAny>;
}

#[derive(Debug, Clone, PartialEq)]
pub struct ExecutionInput_Default {
    pub operation_text: String,
    pub operation_name: Option<String>,
    pub operation_id: String,
    pub variables: HashMap<String, Option<KotlinAny>>,
    pub execution_id: String,
    pub request_context: Option<KotlinAny>,
}

impl ExecutionInput_Default {
    pub fn new(operation_text: String, operation_name: Option<String>, operation_id: String, variables: HashMap<String, Option<KotlinAny>>, execution_id: String, request_context: Option<KotlinAny>) -> Self {
        Self { operation_text, operation_name, operation_id, variables, execution_id, request_context }
    }
}

pub struct ExecutionInput_Companion {

}

impl ExecutionInput_Companion {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn builder(&self) -> Inferred { Builder::new() }

    pub fn create(&self, operation_text: String, operation_name: Option<String>, variables: HashMap<String, Option<KotlinAny>>, request_context: Option<KotlinAny>) -> ExecutionInput { builder().operation_text(operation_text).operation_name(operation_name).variables(variables).request_context(request_context).build() }

    fn generate_operation_id(&self, operation_text: String, operation_name: Option<String>) -> String {
        let hash = operation_text.hash_code().to_string(16);
        return if operation_name != None { format!("{}-{}", hash, operation_name) } else { hash };
    }

    fn generate_execution_id(&self) -> String { UUID::random_uuid()::to_string() }
}

pub struct ExecutionInput_Builder {
    operation_text: Option<String>,
    operation_name: Option<String>,
    operation_id: Option<String>,
    variables: HashMap<String, Option<KotlinAny>>,
    execution_id: Option<String>,
    request_context: Option<KotlinAny>,
}

impl ExecutionInput_Builder {
    pub fn new() -> Self {
        Self { operation_text: None, operation_name: None, operation_id: None, variables: HashMap::new(), execution_id: None, request_context: None }
    }

    pub fn operation_text(&self, operation_text: String) -> Inferred { todo!("translate CallExpression at Kotlin line 110") }

    pub fn operation_name(&self, operation_name: Option<String>) -> Inferred { todo!("translate CallExpression at Kotlin line 113") }

    pub fn operation_id(&self, operation_id: String) -> Inferred { todo!("translate CallExpression at Kotlin line 116") }

    pub fn variables(&self, variables: HashMap<String, Option<KotlinAny>>) -> Inferred { todo!("translate CallExpression at Kotlin line 119") }

    pub fn execution_id(&self, execution_id: String) -> Inferred { todo!("translate CallExpression at Kotlin line 122") }

    pub fn request_context(&self, request_context: Option<KotlinAny>) -> Inferred { todo!("translate CallExpression at Kotlin line 125") }

    pub fn build(&self) -> ExecutionInput {
        let final_operation_text = todo!("translate CallExpression at Kotlin line 128");
        let final_operation_id = self.operation_id.unwrap_or_else(|| generate_operation_id(final_operation_text, self.operation_name));
        let final_execution_id = self.execution_id.unwrap_or_else(|| generate_execution_id());
        return Default::new(final_operation_text, self.operation_name, final_operation_id, self.variables, final_execution_id, self.request_context);
    }
}
