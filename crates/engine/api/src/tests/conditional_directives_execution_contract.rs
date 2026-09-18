// Draft only. Source core/engine/api/src/testFixtures/kotlin/viaduct/engine/runtime/execution/ConditionalDirectivesExecutionContract.kt
use std::collections::{HashMap, HashSet};
use crate::tests::engine_test_module::EngineTestModule;
use crate::tests::mocks::create_engine_object_data;

// Kotlin line 9
pub trait ConditionalDirectivesExecutionContract {
    fn schema_sdl(&self) -> Inferred { todo!("translate StringTemplateExpression at Kotlin line 11").trim_indent() }
    fn create_test_module(&self, hidden_value_resolver_calls: AtomicInteger) -> Inferred { todo!("translate CallExpression at Kotlin line 23") }
    fn skipped_inline_fragment_may_contain_only_spread_to_pruned_fragment(&self) {
        let hidden_value_resolver_calls = AtomicInteger::new();
        assert_query(create_test_module(hidden_value_resolver_calls), todo!("translate StringTemplateExpression at Kotlin line 47").trim_indent(), todo!("translate StringTemplateExpression at Kotlin line 61"));
        assert_eq!(0, hidden_value_resolver_calls.get());
    }
}
