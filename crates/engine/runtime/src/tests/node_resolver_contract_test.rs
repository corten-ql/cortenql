// Draft only. Source core/engine/runtime/src/test/kotlin/viaduct/engine/runtime/execution/NodeResolverContractTest.kt
use std::collections::{HashMap, HashSet};
use crate::tests::engine1_query_execution_contract::Engine1QueryExecutionContract;

// Kotlin line 12
pub struct NodeResolverContractTest {

}

impl NodeResolverContractTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn node_field_executes_in_parallel_with_node_resolver(&self) {
        let y_invoked = AtomicBoolean::new();
        run_node_field_with_failing_node_resolver(y_invoked);
        assert!(y_invoked.get());
    }

    pub fn node_resolver_reads_from_dataloader_cache(&self) {
        let node_resolver_calls = ConcurrentHashMap::new();
        run_repeated_node_reference(node_resolver_calls);
        assert_eq!(map_of(todo!("translate BinaryExpression at Kotlin line 29")), node_resolver_calls.todo!("translate CallExpression at Kotlin line 29"));
    }

    pub fn non_selective_node_resolver_reads_from_dataloader_cache_for_different_selection_sets(&self) {
        todo!("translate CallExpression at Kotlin line 35");
    }

    pub fn node_resolver_not_executed_twice_for_the_same_query_path(&self) {
        let node_resolver_calls = AtomicInteger::new();
        run_node_read_by_query_selections(node_resolver_calls);
        assert_eq!(1, node_resolver_calls.get());
    }
}
