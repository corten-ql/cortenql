// Draft only. Source core/engine/runtime/src/test/kotlin/viaduct/engine/runtime/execution/MatLedgerImplTest.kt
use std::collections::{HashMap, HashSet};
use vd_shared_arbitrary::util_63014771::as_viaduct_schema;
use vd_engine_api::engine_object_data::EngineObjectData;
use vd_engine_api::resolved_engine_object_data::ResolvedEngineObjectData;
use vd_engine_api::materialized_field_value_reader::MaterializedFieldValueReader;
use crate::key_tree::KeyTree;
use crate::mat::Mat;
use crate::mat_ledger::MatLedger;
use crate::mat_path::MatPath;
use crate::mat_result::MatResult;
use crate::tests::key_tree_builder::build;
use crate::object_engine_result::ObjectEngineResult;

// Kotlin line 43
pub struct MatLedgerImplTest {
    schema: String,
    foo: Inferred,
    bar: Inferred,
}

impl MatLedgerImplTest {
    pub fn new() -> Self {
        Self { schema: todo!("translate StringTemplateExpression at Kotlin line 44").trim_indent().as_viaduct_schema, foo: todo!("translate PostfixExpression at Kotlin line 48"), bar: todo!("translate PostfixExpression at Kotlin line 49") }
    }

    pub fn ready_source_resolution_traverses_aliases_and_list_members(&self) { todo!("translate CallExpression at Kotlin line 53") }

    pub fn ready_source_resolution_defers_pending_initial_materialization(&self) { todo!("translate CallExpression at Kotlin line 68") }

    pub fn ready_source_resolution_does_not_invoke_an_asynchronous_ancestor_reader(&self) { todo!("translate CallExpression at Kotlin line 86") }

    pub fn ready_source_resolution_preserves_failed_materializations(&self) { todo!("translate CallExpression at Kotlin line 106") }

    fn test_parameters(&self) -> ExecutionParameters { todo!("translate CallExpression at Kotlin line 1482") }

    fn mk_mat_path(&self, root_type: GraphQLObjectType, segments: Segment) -> MatPath { MatPath::new(root_type, segments.to_list()) }

    fn mk_mat_segment(&self, type_: GraphQLObjectType, field_name: String, response_key: String, arguments: HashMap<String, Option<KotlinAny>>, indices: Vec<i32>) -> Segment { mk_mat_segment(type_, key(field_name, response_key, arguments), indices) }

    fn mk_mat_segment(&self, type_: GraphQLObjectType, key: Key, indices: Vec<i32>) -> Segment { Segment::new(type_, key, indices) }

    fn key(&self, name: String, alias: Option<String>, arguments: HashMap<String, Option<KotlinAny>>) -> Key { ObjectEngineResult::Key::new(name, alias, arguments) }

    fn new_ledger(&self, mat: Mat) -> MatLedgerImpl { MatLedgerImpl::new(mat, MaterializedFieldValueReader::default) }

    async fn source_at(&self, path: MatPath, key: Key) -> Option<EngineObjectData> { todo!("translate WhenExpression at Kotlin line 1518") }

    fn successful_mat(&self, source: Option<EngineObjectData>) -> Mat { todo!("translate CallExpression at Kotlin line 1523") }

    async fn fetch_field(&self, path: MatPath, field_name: String) -> Option<KotlinAny> { check_not_null(source_at(path, key(field_name))).fetch(field_name) }

    async fn initialize(&self, coverage: KeyTree, source: Option<EngineObjectData>) {
        initialize(MatResult::new(coverage, Result::success(source)));
    }
}

pub struct MatLedgerImplTest_Fetch {

}

impl MatLedgerImplTest_Fetch {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn returns_top_level_field_values(&self) { todo!("translate CallExpression at Kotlin line 119") }

    pub fn returns_nested_field_values(&self) { todo!("translate CallExpression at Kotlin line 134") }

    pub fn returns_initialized_node_id_without_invoking_mat(&self) { todo!("translate CallExpression at Kotlin line 156") }

    pub fn returns_initialized___typename_without_invoking_mat(&self) { todo!("translate CallExpression at Kotlin line 172") }

    pub fn returns_list_values(&self) { todo!("translate CallExpression at Kotlin line 188") }

    pub fn uses_the_same_list_index_across_materializations(&self) { todo!("translate CallExpression at Kotlin line 214") }

    pub fn throws_when_list_member_type_diverges_across_materializations(&self) { todo!("translate CallExpression at Kotlin line 265") }

    pub fn throws_when_no_mat_covers_the_field(&self) { todo!("translate CallExpression at Kotlin line 317") }

    pub fn returns_null_when_a_covered_result_source_is_null(&self) { todo!("translate CallExpression at Kotlin line 337") }

    pub fn throws_when_a_list_index_is_out_of_range(&self) { todo!("translate CallExpression at Kotlin line 353") }

    pub fn returns_null_when_a_value_in_traversal_path_is_null(&self) { todo!("translate CallExpression at Kotlin line 373") }

    pub fn reports_missing_when_a_field_on_the_path_is_missing(&self) { todo!("translate CallExpression at Kotlin line 397") }

    pub fn custom_reader_traverses_aliased_objects_and_list_elements(&self) { todo!("translate CallExpression at Kotlin line 415") }

    pub fn custom_reader_reports_a_missing_field_on_the_path_as_missing(&self) { todo!("translate CallExpression at Kotlin line 450") }

    pub fn propagates_mat_exceptions_without_wrapping(&self) { todo!("translate CallExpression at Kotlin line 472") }

    pub fn failed_mat_results_throw_on_covered_reads(&self) { todo!("translate CallExpression at Kotlin line 490") }

    pub fn failed_mat_results_do_not_poison_already_covered_fields(&self) { todo!("translate CallExpression at Kotlin line 512") }

    pub fn materializes_aliased_terminal_keys_with_different_arguments_separately(&self) { todo!("translate CallExpression at Kotlin line 541") }

    pub fn materializes_aliased_path_keys_with_different_arguments_separately(&self) { todo!("translate CallExpression at Kotlin line 571") }
}

pub struct MatLedgerImplTest_EnsureCoverage {

}

impl MatLedgerImplTest_EnsureCoverage {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn initial_materialization_records_result(&self) { todo!("translate CallExpression at Kotlin line 632") }

    pub fn launched_work_starts_after_the_result_and_its_surplus_coverage_are_recorded(&self) { todo!("translate CallExpression at Kotlin line 653") }

    pub fn initial_result_covers_selections_without_invoking_mat(&self) { todo!("translate CallExpression at Kotlin line 676") }

    pub fn materializes_fields_absent_from_recorded_coverage(&self) { todo!("translate CallExpression at Kotlin line 697") }

    pub fn initialization_is_at_most_once(&self) { todo!("translate CallExpression at Kotlin line 735") }

    pub fn concurrent_requests_share_one_materialization(&self) { todo!("translate CallExpression at Kotlin line 749") }

    pub fn concurrent_disjoint_requests_are_materialized_concurrently(&self) { todo!("translate CallExpression at Kotlin line 776") }

    pub fn mixed_request_materializes_coverage_absent_from_all_pending_requests(&self) { todo!("translate CallExpression at Kotlin line 832") }

    pub fn direct_mat_exceptions_wake_waiters_and_permit_retry(&self) { todo!("translate CallExpression at Kotlin line 901") }

    pub fn cancellation_during_mat_wakes_waiters_and_permits_retry(&self) { todo!("translate CallExpression at Kotlin line 948") }

    pub fn cancellation_after_mat_result_still_records_coverage(&self) { todo!("translate CallExpression at Kotlin line 992") }

    pub fn concurrent_initial_materializations_invoke_mat_once(&self) { todo!("translate CallExpression at Kotlin line 1024") }

    pub fn empty_coverage_completes_during_initial_materialization(&self) { todo!("translate CallExpression at Kotlin line 1062") }

    pub fn mat_can_materialize_disjoint_missing_coverage(&self) { todo!("translate CallExpression at Kotlin line 1087") }
}

pub struct MatLedgerImplTest_ReturnedCoverage {
    requested: Inferred,
    unrequested: Inferred,
    source: Inferred,
    inspections: Inferred,
    result: Inferred,
}

impl MatLedgerImplTest_ReturnedCoverage {
    pub fn new() -> Self {
        Self { requested: KeyTree::todo!("translate CallExpression at Kotlin line 1138"), unrequested: KeyTree::todo!("translate CallExpression at Kotlin line 1141"), source: ResolvedEngineObjectData::new(foo, map_of(todo!("translate BinaryExpression at Kotlin line 1144"), todo!("translate BinaryExpression at Kotlin line 1144"))), inspections: AtomicInteger::new(0), result: MatResult::new(self.requested, Result::success(self.source), todo!("translate LambdaExpression at Kotlin line 1149")) }
    }

    pub fn a_read_within_the_requested_coverage_does_not_inspect_the_returned_data(&self) { todo!("translate CallExpression at Kotlin line 1157") }

    pub fn a_read_outside_the_requested_coverage_is_served_from_the_returned_data(&self) { todo!("translate CallExpression at Kotlin line 1170") }

    pub fn an_earlier_result_that_returned_the_key_wins_over_a_later_result_that_was_asked_for_it(&self) { todo!("translate CallExpression at Kotlin line 1185") }

    pub fn a_read_that_the_returned_data_does_not_cover_is_materialized(&self) { todo!("translate CallExpression at Kotlin line 1227") }

    pub fn subtree_includes_returned_coverage(&self) { todo!("translate CallExpression at Kotlin line 1246") }

    pub fn a_failed_inspection_adds_no_coverage_and_does_not_fail_other_reads(&self) { todo!("translate CallExpression at Kotlin line 1255") }

    pub fn a_canceled_inspection_is_not_swallowed(&self) { todo!("translate CallExpression at Kotlin line 1287") }

    pub fn a_suspended_inspection_does_not_block_another_materialization_from_publishing(&self) { todo!("translate CallExpression at Kotlin line 1300") }

    pub fn initializing_twice_is_rejected(&self) {
        let ledger = new_ledger(Mat::null);
        ledger.initialize(self.result);
        todo!("translate CallExpression at Kotlin line 1351");
    }
}

pub struct MatLedgerImplTest_SubtreeAt {

}

impl MatLedgerImplTest_SubtreeAt {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn initialized_reports_initial_result_keys_as_covered(&self) { todo!("translate CallExpression at Kotlin line 1359") }

    pub fn empty(&self) { todo!("translate CallExpression at Kotlin line 1372") }

    pub fn simple(&self) { todo!("translate CallExpression at Kotlin line 1380") }

    pub fn unions_result_trees(&self) { todo!("translate CallExpression at Kotlin line 1392") }

    pub fn keeps_different_field_instances_in_separate_subtrees(&self) { todo!("translate CallExpression at Kotlin line 1432") }
}
