// Draft only. Source core/engine/runtime/src/test/kotlin/viaduct/engine/runtime/execution/Utils.kt
use std::collections::{HashMap, HashSet};
use vd_shared_arbitrary::viaducts::dump;
use vd_engine_api::coordinate::Coordinate;
use vd_engine_api::engine_object_data::EngineObjectData;
use vd_engine_api::incremental_execution_result::IncrementalExecutionResult;
use vd_engine_api::tests::engine_test_module::EngineTestModule;
use vd_engine_api::tests::feature_test::FeatureTest;
use vd_engine_api::tests::mock_tenant_module_dsl::MockTenantModuleDSL;
use vd_engine_api::tests::mocks::create_engine_object_data;
use crate::field_resolution_result::FieldResolutionResult;
use crate::object_engine_result_impl::ObjectEngineResultImpl;
use crate::value::Value;
use crate::key_tree::KeyTree;
use crate::tests::key_tree_builder::KeyTreeBuilder;
use crate::tests::key_tree_builder::build;
use vd_service_api::execution_input::ExecutionInput;
use vd_service_api::execution_result::ExecutionResult;
use vd_service_api::viaduct::Viaduct;

// Kotlin line 34
pub fn run_query_with_timeout(receiver: Viaduct, input: ExecutionInput, timeout: Duration) -> Standard { todo!("translate CallExpression at Kotlin line 38") }

// Kotlin line 44
pub fn run_query_with_timeout(receiver: FeatureTest, query: String, variables: HashMap<String, Option<KotlinAny>>, timeout: Duration, incremental_execution: bool) -> ExecutionResult {
    let input = viaduct.engine.api.ExecutionInput::new(query, variables, Any::new());
    return todo!("translate CallExpression at Kotlin line 57");
}

// Kotlin line 66
pub struct ViaductAndInputComparator {

}

impl ViaductAndInputComparator {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn compare(&self, o1: (Viaduct, ExecutionInput), o2: (Viaduct, ExecutionInput)) -> i32 {
        let len1 = o1.first.dump().len() + o1.second.operation_text.len();
        let len2 = o2.first.dump().len() + o2.second.operation_text.len();
        return len1.compare_to(len2);
    }
}

// Kotlin line 77
pub fn dump(viaduct: Viaduct, input: ExecutionInput, result: Result<ExecutionResult>) -> String { todo!("translate CallExpression at Kotlin line 82") }

// Kotlin line 94
pub fn object_type(receiver: MockTenantModuleDSL<KotlinAny>, name: String) -> GraphQLObjectType { todo!("translate PostfixExpression at Kotlin line 94") }

// Kotlin line 96
pub fn create_engine_object_data(receiver: MockTenantModuleDSL<KotlinAny>, name: String, pairs: (String, Option<KotlinAny>)) -> EngineObjectData { create_engine_object_data(object_type(name), pairs.to_map()) }

// Kotlin line 101
pub fn create_engine_object_data(receiver: MockTenantModuleDSL<KotlinAny>, name: String, data: HashMap<String, Option<KotlinAny>>) -> EngineObjectData { create_engine_object_data(object_type(name), data) }

// Kotlin line 106
pub async fn maybe_collect_updates(receiver: ExecutionResult) {
    if todo!("translate IsExpression at Kotlin line 107") {
        todo!("translate TryExpression at Kotlin line 108");
    };
}

// Kotlin line 116
pub fn mk_execution_parameters(schema_sdl: String, coordinate: Coordinate, query: String, configure: Inferred) -> ExecutionParameters {
    let mut parameters: ExecutionParameters;
    todo!("translate CallExpression at Kotlin line 128").todo!("translate CallExpression at Kotlin line 136");
    return parameters;
}

// Kotlin line 148
pub fn mk_execution_parameters() -> ExecutionParameters { mk_execution_parameters("extend type Query { value: Int }".to_owned(), todo!("translate BinaryExpression at Kotlin line 151"), "{ value }".to_owned()) }

// Kotlin line 155
pub fn mk_object_completion_parameters(receiver: CoroutineScope, schema_sdl: String, coordinate: Coordinate, query: String) -> ExecutionParameters {
    let captured = mk_execution_parameters(schema_sdl, coordinate, query);
    let object_type = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 161");
    return captured.for_object_traversal(check_not_null(captured.field), ObjectEngineResultImpl::new_for_type(object_type), captured.local_context, None).copy(captured.constants.copy(todo!("translate LambdaExpression at Kotlin line 169"), coroutine_context), ErrorAccumulator::new());
}

// Kotlin line 174
pub fn set_raw_field_value(ctx: ExecutionParameters, field: CollectedField, value: Value<FieldResolutionResult>) {
    let field_ctx = ctx.for_field(ctx.current_object_engine_result.type_, field);
    ctx.current_object_engine_result.todo!("translate CallExpression at Kotlin line 180");
}

// Kotlin line 186
pub fn mk_defer(label: Option<String>) -> Defer { Defer::new(label, Directive::new_directive()::name("defer".to_owned())::build()) }

// Kotlin line 188
pub fn build(receiver: Companion, parameters: ExecutionParameters, build: Inferred) -> KeyTree { build(parameters.engine_execution_context.active_schema, build) }
