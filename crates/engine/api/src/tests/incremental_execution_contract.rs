// Draft only. Source core/engine/api/src/testFixtures/kotlin/viaduct/engine/runtime/execution/IncrementalExecutionContract.kt
use std::collections::{HashMap, HashSet};
use vd_engine_wiring::engine_configuration::EngineConfiguration;
use crate::engine::Engine;
use crate::execution_input::ExecutionInput;
use crate::incremental_execution_result::IncrementalExecutionResult;
use crate::tests::engine_test_module::EngineTestModule;
use crate::tests::mocks::MockFieldUnbatchedResolverExecutor;
use crate::tests::feature_test::run_standard_viaduct_feature_test;

// Kotlin line 30
pub trait IncrementalExecutionContract {
    fn run_incremental_test(&self, module: EngineTestModule, block: Inferred);
    fn deferred_fields_arrive_incrementally_when_supported_and_otherwise_in_a_complete_result(&self, incremental_execution: bool) {
        let started = CompletableDeferred::new();
        let release = CompletableDeferred::new();
        let mut calls = 0;
        let module = todo!("translate CallExpression at Kotlin line 42");
        todo!("translate CallExpression at Kotlin line 48");
    }
    fn multiple_deferred_groups_preserve_data_labels_and_completion(&self, reverse_completion_order: bool) {
        let completion_order = if reverse_completion_order { vec!["second".to_owned(), "first".to_owned()] } else { vec!["first".to_owned(), "second".to_owned()] };
        let releases = map_of(todo!("translate BinaryExpression at Kotlin line 94"), todo!("translate BinaryExpression at Kotlin line 94"));
        let module = todo!("translate CallExpression at Kotlin line 95");
        todo!("translate CallExpression at Kotlin line 107");
    }
    fn absent_defer_or_a_request_opt_out_returns_a_complete_result(&self, incremental_execution: bool) {
        todo!("translate CallExpression at Kotlin line 151");
    }
    fn false_defer_condition_returns_a_complete_result(&self) {
        todo!("translate CallExpression at Kotlin line 159");
    }
    fn deferred_resolver_errors_survive_incremental_or_complete_delivery(&self) {
        todo!("translate CallExpression at Kotlin line 169");
    }
    fn invalid_requests_return_complete_errors_without_invoking_resolvers(&self, query: String) {
        let mut calls = 0;
        todo!("translate CallExpression at Kotlin line 198");
    }
}

// Kotlin line 213
pub fn run_incremental_engine_test(receiver: EngineTestModule, engine2_enabled: bool, config: EngineConfiguration, block: Inferred) {
    todo!("translate CallExpression at Kotlin line 218");
}

// Kotlin line 230
fn incremental_module(resolve: Box<dyn Fn() -> String>) -> EngineTestModule { todo!("translate CallExpression at Kotlin line 231") }

// Kotlin line 239
fn input(query: String) -> Inferred { ExecutionInput::new(query, Any::new()) }

// Kotlin line 241
fn assert_complete(result: ExecutionResult, data: HashMap<String, Option<KotlinAny>>) {
    assert_false(todo!("translate IsExpression at Kotlin line 245"));
    assert!(result.errors.is_empty(), result.errors.to_string());
    assert_eq!(map_of(todo!("translate BinaryExpression at Kotlin line 247")), result.to_specification());
}
