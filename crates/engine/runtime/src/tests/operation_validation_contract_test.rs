// Draft only. Source core/engine/runtime/src/test/kotlin/viaduct/engine/runtime/execution/OperationValidationContractTest.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::engine::Engine;
use vd_engine_api::tests::engine_test_module::EngineTestModule;
use crate::tests::engine1_query_execution_contract::Engine1QueryExecutionContract;

// Kotlin line 8
pub struct OperationValidationContractTest {

}

impl OperationValidationContractTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn run_subscription_test(&self, module: EngineTestModule, block: Box<dyn Fn(Engine) -> ()>) -> Inferred { module.todo!("translate CallExpression at Kotlin line 12") }
}
