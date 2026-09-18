// Draft only. Source core/engine/runtime/src/test/kotlin/viaduct/engine/runtime/execution/BatchNodeResolverContractTest.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::tests::engine_test_module::EngineTestModule;
use vd_engine_api::tests::mocks::create_engine_object_data;
use crate::tests::engine1_query_execution_contract::Engine1QueryExecutionContract;

// Kotlin line 16
pub struct BatchNodeResolverContractTest {

}

impl BatchNodeResolverContractTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn node_batch_resolver_throws(&self) {
        todo!("translate SuperExpression at Kotlin line 21").node_batch_resolver_throws();
    }

    pub fn a_nested_query_can_resolve_a_node_still_pending_in_the_outer_batch(&self, selective: bool) {
        todo!("translate SuperExpression at Kotlin line 28").a_nested_query_can_resolve_a_node_still_pending_in_the_outer_batch(selective);
    }

    pub fn a_failed_selective_node_result_is_not_reused_for_a_narrower_request(&self) {
        todo!("translate SuperExpression at Kotlin line 34").a_failed_selective_node_result_is_not_reused_for_a_narrower_request();
    }

    pub fn repeated_references_to_a_node_reuse_its_batch_result(&self, selective: bool) {
        todo!("translate SuperExpression at Kotlin line 40").repeated_references_to_a_node_reuse_its_batch_result(selective);
    }

    pub fn repeated_selective_references_to_a_node_reuse_its_batch_result(&self) {
        todo!("translate SuperExpression at Kotlin line 46").repeated_references_to_a_node_reuse_its_batch_result(true);
    }

    pub fn node_reads_after_a_nested_mutation_observe_its_write(&self, selective: bool) {
        todo!("translate SuperExpression at Kotlin line 53").node_reads_after_a_nested_mutation_observe_its_write(selective);
    }

    pub fn a_narrower_selective_request_gets_its_own_result_after_a_partial_wider_result(&self) {
        todo!("translate SuperExpression at Kotlin line 59").a_narrower_selective_request_gets_its_own_result_after_a_partial_wider_result();
    }

    pub fn excluded_selection_metadata_distinguishes_selective_node_requests(&self) {
        todo!("translate SuperExpression at Kotlin line 65").excluded_selection_metadata_distinguishes_selective_node_requests();
    }

    pub fn a_field_batch_can_read_a_node_that_depends_on_another_item_in_that_batch(&self) {
        todo!("translate SuperExpression at Kotlin line 71").a_field_batch_can_read_a_node_that_depends_on_another_item_in_that_batch();
    }

    pub fn node_resolver_reads_from_dataloader_cache(&self) {
        let exec_counts = ConcurrentHashMap::new();
        todo!("translate CallExpression at Kotlin line 77").todo!("translate CallExpression at Kotlin line 109");
        assert_eq!(map_of(todo!("translate BinaryExpression at Kotlin line 114")), exec_counts.todo!("translate CallExpression at Kotlin line 114"));
    }

    pub fn non_selective_node_batch_resolver_reads_from_dataloader_cache_for_different_selection_sets(&self) {
        let exec_counts = ConcurrentHashMap::new();
        todo!("translate CallExpression at Kotlin line 122").todo!("translate CallExpression at Kotlin line 154");
        assert_eq!(map_of(todo!("translate BinaryExpression at Kotlin line 160")), exec_counts.todo!("translate CallExpression at Kotlin line 160"));
    }

    pub fn selective_node_batch_resolver_does_not_read_from_dataloader_cache_for_different_selection_sets(&self) {
        let exec_counts = ConcurrentHashMap::new();
        todo!("translate CallExpression at Kotlin line 168").todo!("translate CallExpression at Kotlin line 200");
        assert_eq!(map_of(todo!("translate BinaryExpression at Kotlin line 206")), exec_counts.todo!("translate CallExpression at Kotlin line 206"));
    }

    pub fn selective_node_batch_resolver_reads_from_dataloader_cache_for_same_selection_sets(&self) {
        let exec_counts = ConcurrentHashMap::new();
        todo!("translate CallExpression at Kotlin line 213").todo!("translate CallExpression at Kotlin line 245");
        assert_eq!(map_of(todo!("translate BinaryExpression at Kotlin line 252")), exec_counts.todo!("translate CallExpression at Kotlin line 252"));
    }
}
