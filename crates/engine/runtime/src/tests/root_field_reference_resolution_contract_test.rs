// Draft only. Source core/engine/runtime/src/test/kotlin/viaduct/engine/runtime/execution/RootFieldReferenceResolutionContractTest.kt
use std::collections::{HashMap, HashSet};
use vd_engine_wiring::engine_configuration::EngineConfiguration;
use vd_engine_api::tests::mocks::MockFieldUnbatchedResolverExecutor;
use vd_engine_api::tests::mocks::MockTenantModuleBootstrapper;
use vd_engine_api::tests::mocks::create_engine_object_data;
use vd_engine_api::tests::feature_test::feature_test_default;
use crate::tests::engine1_query_execution_contract::Engine1QueryExecutionContract;

// Kotlin line 18
pub struct RootFieldReferenceResolutionContractTest {

}

impl RootFieldReferenceResolutionContractTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn nested_factory_references_stay_lazy_with_field_mat_enabled(&self, selective: bool) {
        let factory_calls = AtomicInteger::new();
        todo!("translate CallExpression at Kotlin line 23").todo!("translate CallExpression at Kotlin line 68");
    }

    pub fn equivalent_factory_references_share_execution_while_distinct_arguments_resolve_independently(&self) {
        let factory_calls = AtomicInteger::new();
        run_equal_and_distinct_factory_references(factory_calls);
        assert_eq!(2, factory_calls.get());
    }
}
