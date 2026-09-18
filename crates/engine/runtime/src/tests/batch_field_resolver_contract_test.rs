// Draft only. Source core/engine/runtime/src/test/kotlin/viaduct/engine/runtime/execution/BatchFieldResolverContractTest.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::tests::engine_test_module::EngineTestModule;
use vd_engine_api::tests::mocks::create_engine_object_data;
use crate::tests::engine1_query_execution_contract::Engine1QueryExecutionContract;

// Kotlin line 14
pub struct BatchFieldResolverContractTest {

}

impl BatchFieldResolverContractTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn field_batch_resolver_does_not_read_from_dataloader_cache(&self) {
        let exec_counts = ConcurrentHashMap::new();
        todo!("translate CallExpression at Kotlin line 19").todo!("translate CallExpression at Kotlin line 55");
        assert_eq!(map_of(todo!("translate BinaryExpression at Kotlin line 60")), exec_counts.todo!("translate CallExpression at Kotlin line 60"));
    }
}
