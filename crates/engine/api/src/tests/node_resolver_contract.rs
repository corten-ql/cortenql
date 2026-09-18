// Draft only. Source core/engine/api/src/testFixtures/kotlin/viaduct/engine/runtime/execution/NodeResolverContract.kt
use std::collections::{HashMap, HashSet};
use crate::engine_object_data::EngineObjectData;
use crate::tests::engine_test_module::EngineTestModule;
use crate::tests::mocks::create_engine_object_data;

// Kotlin line 16
pub trait NodeResolverContract {
    fn schema_sdl(&self) -> Inferred { todo!("translate StringTemplateExpression at Kotlin line 18").trim_indent() }
    fn execute(&self, behavior: Behavior) -> ExecutionOutcome {
        let mut node_resolver_called = false;
        let module = todo!("translate CallExpression at Kotlin line 39");
        let query = if behavior == Behavior::id_only { "{ baz { id } }".to_owned() } else { "{ baz { x } }".to_owned() };
        return ExecutionOutcome::new(execute_query(module, query), node_resolver_called);
    }
    fn node_resolver_returns_value(&self) {
        let outcome = execute(Behavior::returns_value);
        assert_eq!(map_of(todo!("translate BinaryExpression at Kotlin line 65")), outcome.result.to_specification()["data".to_owned()]);
        assert!(outcome.result.errors.is_empty());
        assert!(outcome.node_resolver_called);
    }
    fn node_resolver_runs_for_id_only_selection(&self) {
        let outcome = execute(Behavior::id_only);
        assert!(outcome.node_resolver_called);
        assert!(outcome.result.errors.is_empty());
    }
    fn node_resolver_failure_appears_at_node_path(&self) {
        let outcome = execute(Behavior::throws);
        assert_eq!(map_of(todo!("translate BinaryExpression at Kotlin line 80")), outcome.result.to_specification()["data".to_owned()]);
        assert!(outcome.result.errors.todo!("translate CallExpression at Kotlin line 81"));
    }
    fn node_reference_nested_inside_resolver_response(&self) {
        todo!("translate CallExpression at Kotlin line 86");
    }
    fn failing_node_resolver_reports_one_error_when_its_child_field_has_a_resolver(&self) -> Inferred { run_node_field_with_failing_node_resolver() }
    fn run_node_field_with_failing_node_resolver(&self, y_invoked: AtomicBoolean) {
        todo!("translate CallExpression at Kotlin line 124");
    }
    fn awaits_completion_for_node_in_required_selection_set(&self) {
        todo!("translate CallExpression at Kotlin line 158");
    }
    fn list_of_nodes(&self) {
        todo!("translate CallExpression at Kotlin line 208");
    }
    fn node_resolver_does_not_batch(&self) {
        let exec_counts = ConcurrentHashMap::new();
        todo!("translate CallExpression at Kotlin line 257");
    }
    fn repeated_node_reference_returns_the_node_values(&self) -> Inferred { run_repeated_node_reference() }
    fn run_repeated_node_reference(&self, node_resolver_calls: ConcurrentHashMap<String, AtomicInteger>) {
        todo!("translate CallExpression at Kotlin line 313");
    }
    fn repeated_node_reference_with_different_selections_returns_all_values(&self) -> Inferred { run_repeated_node_reference_with_different_selections() }
    fn run_repeated_node_reference_with_different_selections(&self, node_resolver_calls: ConcurrentHashMap<String, AtomicInteger>) {
        todo!("translate CallExpression at Kotlin line 346");
    }
    fn selective_node_resolver_does_not_read_from_dataloader_cache_if_selection_set_does_not_cover(&self) {
        let exec_counts = ConcurrentHashMap::new();
        todo!("translate CallExpression at Kotlin line 380");
    }
    fn node_reference_list_with_single_item_failure(&self) {
        todo!("translate CallExpression at Kotlin line 414");
    }
    fn node_field_and_query_selections_read_the_same_node_data(&self) -> Inferred { run_node_read_by_query_selections() }
    fn run_node_read_by_query_selections(&self, node_resolver_calls: AtomicInteger) {
        todo!("translate CallExpression at Kotlin line 450");
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NodeResolverContract_Behavior {
    RETURNS_VALUE,
    ID_ONLY,
    THROWS
}

#[derive(Debug, Clone, PartialEq)]
pub struct NodeResolverContract_ExecutionOutcome {
    pub result: ExecutionResult,
    pub node_resolver_called: bool,
}

impl NodeResolverContract_ExecutionOutcome {
    pub fn new(result: ExecutionResult, node_resolver_called: bool) -> Self {
        Self { result, node_resolver_called }
    }
}
