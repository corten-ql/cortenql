// Draft only. Source core/engine/runtime/src/test/kotlin/viaduct/engine/runtime/execution/SubqueryExecutionContractTest.kt
use std::collections::{HashMap, HashSet};
use vd_engine_wiring::engine_configuration::EngineConfiguration;
use vd_engine_api::execution_input::ExecutionInput;
use vd_engine_api::tests::engine_test_module::EngineTestModule;
use vd_engine_api::tests::feature_test::FeatureTest;
use vd_engine_api::tests::mocks::create_engine_object_data;
use vd_engine_api::tests::feature_test::feature_test_default;
use vd_engine_api::tests::feature_test::fetch_as;
use crate::engine_execution_context_impl::EngineExecutionContextImpl;

// Kotlin line 24
pub struct SubqueryExecutionContractTestCases {
// REVIEW excluded engine selector:     pub flag_manager: FlagManager,
}

impl SubqueryExecutionContractTestCases {
// REVIEW excluded engine selector:     pub fn new(flag_manager: FlagManager) -> Self {
// REVIEW excluded engine selector:         Self { flag_manager }
    }

    pub fn subquery_execution_emits_metric(&self) {
        let meter_registry = SimpleMeterRegistry::new();
        let engine_config = EngineConfiguration::feature_test_default::copy(meter_registry);
        todo!("translate CallExpression at Kotlin line 34").todo!("translate CallExpression at Kotlin line 71");
    }

    pub fn ctx_query_wraps_query_plan_build_failures_in_subquery_execution_exception(&self) {
        todo!("translate CallExpression at Kotlin line 90").todo!("translate CallExpression at Kotlin line 127");
    }

    fn run_query_with_timeout(&self, query: String, variables: HashMap<String, Option<KotlinAny>>, timeout_millis: i64) -> ExecutionResult {
        let input = ExecutionInput::new(query, variables, Any::new());
        return kotlinx.coroutines.todo!("translate CallExpression at Kotlin line 148");
    }

    fn run_feature_test(&self, without_default_query_node_resolvers: bool, engine_config: EngineConfiguration, block: Inferred) {
// REVIEW excluded engine selector:         run_feature_test_once(without_default_query_node_resolvers, engine_config.copy(self.flag_manager), block);
    }
}

// Kotlin line 170
pub struct SubqueryExecutionContractTest {

}

impl SubqueryExecutionContractTest {
    pub fn new() -> Self {
        Self {  }
    }
}

pub struct SubqueryExecutionContractTest_Legacy {

}

impl SubqueryExecutionContractTest_Legacy {
    pub fn new() -> Self {
        Self {  }
    }
}

pub struct SubqueryExecutionContractTest_Mat {

}

impl SubqueryExecutionContractTest_Mat {
    pub fn new() -> Self {
        Self {  }
    }
}
