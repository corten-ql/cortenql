// Draft only. Source core/engine/runtime/src/test/kotlin/viaduct/engine/runtime/execution/BasicFeatureExecutionTest.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::tests::engine_test_module::EngineTestModule;
use crate::tests::engine1_query_execution_contract::Engine1QueryExecutionContract;
use crate::required_selections_are_schematically_valid::RequiredSelectionsAreInvalid;

// Kotlin line 11
pub struct BasicFeatureExecutionTest {

}

impl BasicFeatureExecutionTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn resolver_with_checker_test(&self) {
        todo!("translate SuperExpression at Kotlin line 15").resolver_with_checker_test();
    }

    pub fn test_invalid_object_fragment(&self) {
        let error = todo!("translate CallExpression at Kotlin line 20");
        assert!(error.message.or_empty().contains("bar".to_owned()), error.message.or_empty());
    }

    pub fn test_invalid_query_fragment(&self) {
        let error = todo!("translate CallExpression at Kotlin line 36");
        assert!(error.message.or_empty().contains("bar".to_owned()), error.message.or_empty());
    }
}
