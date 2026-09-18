// Draft only. Source core/engine/runtime/src/test/kotlin/viaduct/engine/runtime/EngineResultLocalContextTest.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 10
pub struct EngineResultLocalContextTest {

}

impl EngineResultLocalContextTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn test_engine_result_local_context_properties(&self) {
        let root_engine_result = mockk();
        let current_object_engine_result = mockk();
        let query_engine_result = mockk();
        let gj_parameters = mockk();
        let execution_context = mockk();
        let context = EngineResultLocalContext::new(root_engine_result, current_object_engine_result, query_engine_result, gj_parameters, execution_context);
        assert_eq!(root_engine_result, context.root_engine_result);
        assert_eq!(current_object_engine_result, context.current_object_engine_result);
        assert_eq!(query_engine_result, context.query_engine_result);
    }

    pub fn test_engine_result_local_context_with_different_query_engine_result(&self) {
        let root_engine_result = mockk();
        let current_object_engine_result = mockk();
        let query_engine_result = mockk();
        let gj_parameters = mockk();
        let execution_context = mockk();
        let context = EngineResultLocalContext::new(root_engine_result, current_object_engine_result, query_engine_result, gj_parameters, execution_context);
        assert_eq!(root_engine_result, context.root_engine_result);
        assert_eq!(current_object_engine_result, context.current_object_engine_result);
        assert_eq!(query_engine_result, context.query_engine_result);
        assert_not_same(root_engine_result, current_object_engine_result);
        assert_not_same(root_engine_result, query_engine_result);
        assert_not_same(current_object_engine_result, query_engine_result);
    }
}
