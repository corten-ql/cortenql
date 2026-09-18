// Draft only. Source core/engine/api/src/testFixtures/kotlin/viaduct/engine/runtime/execution/QueryExecutionContract.kt
use std::collections::{HashMap, HashSet};
use vd_engine_wiring::engine_configuration::EngineConfiguration;
use crate::engine::Engine;
use crate::engine_schema::EngineSchema;
use crate::execution_input::ExecutionInput;
use crate::tests::engine_test_module::EngineTestModule;

// Kotlin line 15
pub trait QueryExecutionContract {
    fn run_contract_test(&self, without_default_query_node_resolvers: bool, schema: Option<EngineSchema>, engine_config: Option<EngineConfiguration>, block: Inferred) {
        todo!("translate CallExpression at Kotlin line 22");
    }
    fn execute_query(&self, module: EngineTestModule, query: String) -> ExecutionResult;
    fn assert_query(&self, module: EngineTestModule, query: String, expected_json: String);
    fn assert_query(&self, module: EngineTestModule, query: String, expected_json: String, without_default_query_node_resolvers: bool);
    fn assert_query(&self, module: EngineTestModule, schema: EngineSchema, query: String, expected_json: String);
    fn assert_query_with_timeout(&self, module: EngineTestModule, query: String, expected_json: String);
    fn run_query_test(&self, module: EngineTestModule, without_default_query_node_resolvers: bool, schema: Option<EngineSchema>, engine_config: Option<EngineConfiguration>, block: Box<dyn Fn(QueryRunner) -> ()>);
}

// Kotlin line 67
pub struct QueryRunner {
    execute: Box<dyn Fn(String, HashMap<String, Option<KotlinAny>>) -> ExecutionResult>,
    execute_within: Box<dyn Fn(String, HashMap<String, Option<KotlinAny>>, i64) -> ExecutionResult>,
    pub engine: Engine,
}

impl QueryRunner {
    pub fn new(execute: Box<dyn Fn(String, HashMap<String, Option<KotlinAny>>) -> ExecutionResult>, execute_within: Box<dyn Fn(String, HashMap<String, Option<KotlinAny>>, i64) -> ExecutionResult>, engine: Engine) -> Self {
        Self { execute, execute_within, engine }
    }

    pub fn run_query(&self, query: String, variables: HashMap<String, Option<KotlinAny>>) -> ExecutionResult { invoke(query, variables) }

    pub fn invoke(&self, query: String, variables: HashMap<String, Option<KotlinAny>>) -> ExecutionResult { execute(query, variables) }

    pub fn with_timeout(&self, query: String, variables: HashMap<String, Option<KotlinAny>>, timeout_millis: i64) -> ExecutionResult { execute_within(query, variables, timeout_millis) }

    pub fn run_concurrently(&self, query: String, request_contexts: Vec<KotlinAny>, timeout_millis: i64) -> Vec<ExecutionResult> { todo!("translate CallExpression at Kotlin line 94") }

    pub fn run_incremental(&self, query: String, variables: HashMap<String, Option<KotlinAny>>, timeout_millis: i64, incremental_execution: bool) -> ExecutionResult {
        let input = ExecutionInput::new(query, variables, Any::new());
        return todo!("translate CallExpression at Kotlin line 113");
    }
}
