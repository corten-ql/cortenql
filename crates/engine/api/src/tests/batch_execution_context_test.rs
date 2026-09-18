// Draft only. Source core/engine/api/src/test/kotlin/viaduct/engine/api/BatchExecutionContextTest.kt
use std::collections::{HashMap, HashSet};
use vd_shared_apiannotations::internal_api::InternalApi;

// Kotlin line 9
pub struct BatchExecutionContextTest {

}

impl BatchExecutionContextTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn invocation_context_for_returns_the_receiver_when_it_carries_no_invocation_contexts(&self) {
        let plain = mockk();
        assert_same(plain, plain.invocation_context_for("anything".to_owned()));
    }

    pub fn invocation_context_for_preserves_decorators_outside_a_batch(&self) {
        let decorated = todo!("translate ObjectLiteralExpression at Kotlin line 20");
        assert_same(decorated, decorated.invocation_context_for("anything".to_owned()));
    }

    pub fn invocation_context_for_returns_the_context_selected_by_the_batch(&self) {
        let first = mockk();
        let second = mockk();
        let invocations = map_of(todo!("translate BinaryExpression at Kotlin line 29"), todo!("translate BinaryExpression at Kotlin line 29"));
        let context: EngineExecutionContext = todo!("translate ObjectLiteralExpression at Kotlin line 30");
        assert_same(first, context.invocation_context_for("a".to_owned()));
        assert_same(second, context.invocation_context_for("b".to_owned()));
    }

    pub fn invocation_context_for_propagates_a_missing_selector_failure(&self) {
        let failure = IllegalStateException::new("Selector was never captured".to_owned());
        let context: EngineExecutionContext = todo!("translate ObjectLiteralExpression at Kotlin line 41");
        assert_same(failure, todo!("translate CallExpression at Kotlin line 45"));
    }
}
