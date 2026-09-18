// Draft only. Source core/engine/runtime/src/testFixtures/kotlin/viaduct/engine/runtime/execution/CoroutineContextContract.kt
use std::collections::{HashMap, HashSet};
use vd_service_api::execution_input::ExecutionInput;
use vd_service_api::schema_id::SchemaId;
use vd_service_api::viaduct::Viaduct;

// Kotlin line 23
pub struct CoroutineContextContract {

}

impl CoroutineContextContract {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn create_viaduct(&self, schema_sdl: String, resolve_field: Box<dyn Fn() -> String>, document_provider: PreparsedDocumentProvider) -> Viaduct { todo!("missing body at Kotlin line 29") }

    pub fn queries_preserve_caller_request_scope_in_resolvers_across_suspension(&self) {
        assert_request_context_propagation("query".to_owned());
    }

    pub fn mutations_preserve_caller_request_scope_in_resolvers_across_suspension(&self) {
        assert_request_context_propagation("mutation".to_owned());
    }

    fn assert_request_context_propagation(&self, operation: String) {
        todo!("translate CallExpression at Kotlin line 46");
    }
}

pub struct CoroutineContextContract_RequestScopedDependency {
    ambient_request: ThreadLocal<String>,
}

impl CoroutineContextContract_RequestScopedDependency {
    pub fn new(ambient_request: ThreadLocal<String>) -> Self {
        Self { ambient_request }
    }

    pub fn current_request(&self) -> String { todo!("translate CallExpression at Kotlin line 96") }
}

pub struct CoroutineContextContract_Companion {
    pub schema: String,
}

impl CoroutineContextContract_Companion {
    pub fn new() -> Self {
        Self { schema: todo!("translate StringTemplateExpression at Kotlin line 101").trim_indent() }
    }
}
