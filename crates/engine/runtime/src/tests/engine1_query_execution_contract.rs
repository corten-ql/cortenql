// Draft only. Source core/engine/runtime/src/test/kotlin/viaduct/engine/runtime/Engine1QueryExecutionContract.kt
use std::collections::{HashMap, HashSet};
use vd_engine_wiring::engine_configuration::EngineConfiguration;
use vd_engine_api::engine_schema::EngineSchema;
use vd_engine_api::tests::engine_test_module::EngineTestModule;
use vd_engine_api::tests::query_execution_contract::QueryExecutionContract;
use vd_engine_api::tests::query_execution_contract::QueryRunner;

// Kotlin line 12
pub trait Engine1QueryExecutionContract {
    fn execute_query(&self, module: EngineTestModule, query: String) -> ExecutionResult {
        let mut result: ExecutionResult;
        module.todo!("translate CallExpression at Kotlin line 18");
        return result;
    }
    fn assert_query(&self, module: EngineTestModule, query: String, expected_json: String) {
        module.todo!("translate CallExpression at Kotlin line 27");
    }
    fn assert_query(&self, module: EngineTestModule, query: String, expected_json: String, without_default_query_node_resolvers: bool) {
        module.todo!("translate CallExpression at Kotlin line 38");
    }
    fn assert_query(&self, module: EngineTestModule, schema: EngineSchema, query: String, expected_json: String) {
        module.todo!("translate CallExpression at Kotlin line 49");
    }
    fn assert_query_with_timeout(&self, module: EngineTestModule, query: String, expected_json: String) {
        module.todo!("translate CallExpression at Kotlin line 59");
    }
    fn run_query_test(&self, module: EngineTestModule, without_default_query_node_resolvers: bool, schema: Option<EngineSchema>, engine_config: Option<EngineConfiguration>, block: Box<dyn Fn(QueryRunner) -> ()>) {
        module.todo!("translate CallExpression at Kotlin line 71");
    }
}
