// Draft only. Source core/engine/api/src/test/kotlin/viaduct/engine/api/EngineGraphQLJavaCompatTest.kt
use std::collections::{HashMap, HashSet};
use vd_engine_wiring::engine_factory::EngineFactory;
use crate::engine_graph_ql_java_compat::EngineGraphQLJavaCompat;
use crate::tests::mocks::create_schema_with_wiring;
use vd_engine_runtime::engine_execution_context_impl::EngineExecutionContextImpl;

// Kotlin line 15
pub struct EngineGraphQLJavaCompatTest {

}

impl EngineGraphQLJavaCompatTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn context_creation_defaults_to_incremental_execution(&self) {
        let engine = create_engine();
        let request_context = Any::new();
        let context = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 21");
        assert_eq!(true, context.incremental_execution_enabled);
        assert_same(request_context, context.request_context);
    }

    pub fn context_creation_respects_the_request_option(&self, incremental_execution: bool) {
        let engine = create_engine();
        let request_context = Any::new();
        let context = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 33");
        assert_eq!(incremental_execution, context.incremental_execution_enabled);
        assert_same(request_context, context.request_context);
    }

    pub fn legacy_kotlin_callers_retain_the_default_incremental_execution_option(&self) {
        let engine = create_engine();
        let request_context = Any::new();
        let default_method = Class::for_name(todo!("translate StringTemplateExpression at Kotlin line 44"))::get_method(format!("createEngineExecutionContext\{}", default), todo!("translate ClassLiteralExpression at Kotlin line 46").java, todo!("translate ClassLiteralExpression at Kotlin line 47").java, java.lang.boolean.type_, java.lang.integer.type_, todo!("translate ClassLiteralExpression at Kotlin line 50").java);
        let context = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 53");
        assert_eq!(true, context.incremental_execution_enabled);
        assert_same(request_context, context.request_context);
    }

    fn create_engine(&self) -> EngineGraphQLJavaCompat {
        let schema = create_schema_with_wiring("extend type Query { value: String }".to_owned());
        return todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 61");
    }
}
