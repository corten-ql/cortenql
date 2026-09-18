// Draft only. Source core/engine/api/src/test/kotlin/viaduct/engine/api/observability/ExecutionObservabilityContextTest.kt
use std::collections::{HashMap, HashSet};
use crate::execution_attribution::ExecutionAttribution;
use vd_engine_runtime::execution_observability_context::ExecutionObservabilityContext;

// Kotlin line 8
pub struct ExecutionObservabilityContextTest {

}

impl ExecutionObservabilityContextTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn constructor_with_attribution(&self) {
        let attribution = ExecutionAttribution::from_operation("TestEntity".to_owned());
        let context = ExecutionObservabilityContext::new(attribution);
        assert_eq!(attribution, context.attribution);
    }

    pub fn constructor_with_null_attribution(&self) {
        let context = ExecutionObservabilityContext::new(None);
        assert_eq!(None, context.attribution);
    }
}
