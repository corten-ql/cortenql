// Draft only. Source core/engine/api/src/testFixtures/kotlin/viaduct/engine/runtime/execution/ExecutionInstrumentationContract.kt
use std::collections::{HashMap, HashSet};
use vd_engine_wiring::engine_configuration::EngineConfiguration;
use crate::tests::engine_test_module::EngineTestModule;
use crate::tests::mocks::create_schema_with_wiring;

// Kotlin line 15
pub trait ExecutionInstrumentationContract {
    fn execution_instrumentation(&self) -> Instrumentation;
    fn mixed_introspection_error(&self) -> Option<String> { None }
    fn configured_instrumentation_supports_root_and_field_execution(&self) {
        todo!("translate CallExpression at Kotlin line 21").todo!("translate CallExpression at Kotlin line 23");
    }
    fn configured_instrumentation_preserves_scoped_pure_and_mixed_introspection(&self, query: String) {
        let scoped_schema = create_schema_with_wiring("extend type Query { visible: Int }".to_owned());
        todo!("translate CallExpression at Kotlin line 46").todo!("translate CallExpression at Kotlin line 49");
    }
}
