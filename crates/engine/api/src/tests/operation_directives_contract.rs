// Draft only. Source core/engine/api/src/testFixtures/kotlin/viaduct/engine/runtime/execution/OperationDirectivesContract.kt
use std::collections::{HashMap, HashSet};
use crate::tests::engine_test_module::EngineTestModule;

// Kotlin line 13
pub trait OperationDirectivesContract {
    fn module(&self, resolver_calls: AtomicInteger) -> Inferred { todo!("translate CallExpression at Kotlin line 15") }
    fn validated_operation_directives_permit_field_execution(&self, operation: String) {
        module().todo!("translate CallExpression at Kotlin line 39");
    }
    fn invalid_operation_directives_fail_validation_before_resolver_execution(&self, directive: String, error_reason: String, error_detail: String) {
        let resolver_calls = AtomicInteger::new();
        module(resolver_calls).todo!("translate CallExpression at Kotlin line 63");
    }
}
