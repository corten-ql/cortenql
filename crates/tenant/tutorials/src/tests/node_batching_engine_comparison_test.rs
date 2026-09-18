// Draft only. Source core/tenant/tutorials/src/test/kotlin/viaduct/tenant/tutorial08/NodeBatchingEngineComparisonTest.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::resolver_metadata::ResolverMetadata;
use vd_engine_api::viaduct_resolver_instrumentation::ViaductResolverInstrumentation;
use vd_service_api::execution_input::ExecutionInput;
use vd_service_api::execution_result::ExecutionResult;
use vd_service_api::schema_id::SchemaId;

// Kotlin line 24
pub struct NodeBatchingEngineComparisonTest {

}

impl NodeBatchingEngineComparisonTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn single_product_responses_match_runtime(&self) {
        let responses = execute_in_each_engine(format!("query One(\{}: String!) { product(id: \{}) { name price category } }", id, id), map_of(todo!("translate BinaryExpression at Kotlin line 29")));
        assert_successful_responses_match_runtime(responses);
    }

    pub fn different_product_selections_match_runtime(&self) {
        let responses = execute_in_each_engine(todo!("translate StringTemplateExpression at Kotlin line 38").trim_indent());
        assert_successful_responses_match_runtime(responses);
    }

    pub fn same_product_with_different_selections_matches_runtime(&self) {
        let responses = execute_in_each_engine(todo!("translate StringTemplateExpression at Kotlin line 52").trim_indent());
        assert_successful_responses_match_runtime(responses);
    }

    pub fn covering_product_selections_match_runtime(&self) {
        let responses = execute_in_each_engine(todo!("translate StringTemplateExpression at Kotlin line 65").trim_indent());
        assert_successful_responses_match_runtime(responses);
    }

    pub fn three_products_reach_the_right_results_through_actual_tenant_batches(&self) {
        let responses = execute_in_each_engine(todo!("translate StringTemplateExpression at Kotlin line 78"));
        assert_successful_responses_match_runtime(responses);
        todo!("translate ForExpression at Kotlin line 82");
    }

    pub fn missing_product_errors_match_runtime_apart_from_the_existing_parent_type_difference(&self) {
        let responses = execute_in_each_engine(format!("query Missing(\{}: String!) { product(id: \{}) { name price category } }", id, id), map_of(todo!("translate BinaryExpression at Kotlin line 101")));
        let runtime = responses.get_value(EngineMode::runtime).result;
        todo!("translate ForExpression at Kotlin line 105");
    }

    fn assert_successful_responses_match_runtime(&self, responses: HashMap<EngineMode, Response>) {
        let runtime = responses.get_value(EngineMode::runtime).result;
        todo!("translate ForExpression at Kotlin line 120");
    }

    fn execute_in_each_engine(&self, query: String, variables: HashMap<String, Option<KotlinAny>>) -> HashMap<EngineMode, Response> { todo!("translate CallExpression at Kotlin line 138") }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NodeBatchingEngineComparisonTest_EngineMode {
    RUNTIME,
    RUNTIME2
}

#[derive(Debug, Clone, PartialEq)]
pub struct NodeBatchingEngineComparisonTest_Response {
    pub result: Standard,
    pub batch_sizes: Vec<i32>,
}

impl NodeBatchingEngineComparisonTest_Response {
    pub fn new(result: Standard, batch_sizes: Vec<i32>) -> Self {
        Self { result, batch_sizes }
    }
}
