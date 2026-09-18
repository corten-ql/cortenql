// Draft only. Source core/engine/runtime/src/test/kotlin/viaduct/engine/runtime/execution/DeferExecutionTest.kt
use std::collections::{HashMap, HashSet};
use vd_engine_wiring::engine_configuration::EngineConfiguration;
use vd_engine_api::engine_object_data::EngineObjectData;
use vd_engine_api::execution_input::ExecutionInput;
use vd_engine_api::incremental_execution_result::IncrementalExecutionResult;
use vd_engine_api::resolved_engine_object_data::ResolvedEngineObjectData;
use vd_engine_api::tests::engine_test_module::EngineTestModule;
use vd_engine_api::tests::feature_test::FeatureTest;
use vd_engine_api::tests::mocks::MockFieldUnbatchedResolverExecutor;
use vd_engine_api::tests::mocks::MockTenantModuleBootstrapper;
use vd_engine_api::tests::mocks::create_engine_object_data;
use vd_engine_api::tests::feature_test::feature_test_default;
use vd_engine_api::tests::feature_test::fetch_as;
use crate::composite_local_context::CompositeLocalContext;
use crate::resolver_output_context::ResolverOutputMissingFieldException;
use vd_shared_graphql::tests::result_stream_assertion::StreamErrorComparison;
use vd_shared_graphql::tests::result_stream_assertion::assert_json_stream;
use vd_shared_graphql::tests::result_stream_assertion::assert_valid_defer_stream;
use vd_service_api::execution_result::ExecutionResult;
use vd_service_api::execution_result::IncrementalEntry;

// Kotlin line 61
pub struct DeferExecutionTest {

}

impl DeferExecutionTest {
    pub fn new() -> Self {
        Self {  }
    }

    fn collect_results(&self, query: String, on_initial: Box<dyn Fn(Initial) -> ()>) -> CollectedResults { todo!("translate CallExpression at Kotlin line 179") }

    pub fn demo(&self) {
        todo!("translate CallExpression at Kotlin line 189").todo!("translate CallExpression at Kotlin line 198");
    }

    pub fn demo_with_selective_resolver_fields_in_separate_defer_groups(&self) {
        todo!("translate CallExpression at Kotlin line 226").todo!("translate CallExpression at Kotlin line 249");
    }
}

pub struct DeferExecutionTest_MutationExecutionTests {

}

impl DeferExecutionTest_MutationExecutionTests {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn deferred_mutation_payload_does_not_block_the_next_mutation(&self) {
        assert_mutation_delivery(false);
    }

    pub fn deferred_namespaced_mutation_payload_does_not_block_the_next_mutation(&self) {
        assert_mutation_delivery(true);
    }

    pub fn deferred_mutation_list_items_do_not_block_the_next_mutation(&self) {
        assert_mutation_delivery(false, true);
    }

    pub fn deferred_namespaced_mutation_list_items_do_not_block_the_next_mutation(&self) {
        assert_mutation_delivery(true, true);
    }

    fn assert_mutation_delivery(&self, namespaced: bool, list_payload: bool) {
        let finish_slow = CompletableDeferred::new();
        let mutations = CopyOnWriteArrayList::new();
        let mutation_type = if namespaced { "Actions".to_owned() } else { "Mutation".to_owned() };
        let payload_type = if list_payload { "[Payload]".to_owned() } else { "Payload".to_owned() };
        let schema = if namespaced {
            todo!("translate StringTemplateExpression at Kotlin line 93").trim_indent();
        } else {
            todo!("translate StringTemplateExpression at Kotlin line 99").trim_indent();
        };
        let selections = "first { id ... @defer { slow } } second { id }".to_owned();
        let query = if namespaced { format!("mutation { actions { {} } }", selections) } else { format!("mutation { {} }", selections) };
        let payload = vec!["first".to_owned(), "second".to_owned()].todo!("translate CallExpression at Kotlin line 106");
        let initial_data = if namespaced { map_of(todo!("translate BinaryExpression at Kotlin line 109")) } else { payload };
        todo!("translate CallExpression at Kotlin line 111").todo!("translate CallExpression at Kotlin line 134");
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct DeferExecutionTest_CollectedResults {
    pub initial: Initial,
    pub updates: Vec<Update>,
}

impl DeferExecutionTest_CollectedResults {
    pub fn new(initial: Initial, updates: Vec<Update>) -> Self {
        Self { initial, updates }
    }

    pub fn assert_json_stream(&self, expected: String) {
        (vec![self.initial.to_specification()] + self.updates.todo!("translate CallExpression at Kotlin line 171")).assert_json_stream(expected, StreamErrorComparison::paths);
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct DeferExecutionTest_DemoContext {
    pub name: String,
}

impl DeferExecutionTest_DemoContext {
    pub fn new(name: String) -> Self {
        Self { name }
    }
}

pub struct DeferExecutionTest_NonIncrementalExecutionTests {

}

impl DeferExecutionTest_NonIncrementalExecutionTests {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn execute_completes_nested_defer_selections_in_lists_when_incremental_execution_is_disabled(&self) {
        todo!("translate CallExpression at Kotlin line 294").todo!("translate CallExpression at Kotlin line 307");
    }

    pub fn execute_respects_request_opt_out_when_reusing_a_cached_operation(&self) {
        todo!("translate CallExpression at Kotlin line 331").todo!("translate CallExpression at Kotlin line 333");
    }

    pub fn ordinary_execution_bubbles_nulls_from_deferred_non_null_fields(&self) {
        todo!("translate CallExpression at Kotlin line 362").todo!("translate CallExpression at Kotlin line 371");
    }
}

pub struct DeferExecutionTest_ViaductFeatureTests {

}

impl DeferExecutionTest_ViaductFeatureTests {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn deferred_rss_materializes_missing_selective_output(&self) {
        selective_rss_fixture().todo!("translate CallExpression at Kotlin line 383");
    }

    pub fn initial_data_does_not_wait_for_deferred_rss_materialization(&self) {
        let finish_materialization = CompletableDeferred::new();
        todo!("translate CallExpression at Kotlin line 398").todo!("translate CallExpression at Kotlin line 398");
    }

    pub fn deferred_selective_materialization_failure_preserves_initial_data(&self) {
        todo!("translate CallExpression at Kotlin line 412").todo!("translate CallExpression at Kotlin line 412");
    }

    fn selective_rss_fixture(&self, materialize: Box<dyn Fn() -> ()>) -> MockTenantModuleBootstrapper { todo!("translate CallExpression at Kotlin line 421") }

    pub fn batched_selective_nodes_preserve_different_shapes_across_defer_groups(&self) {
        assert_batched_nodes(None);
    }

    pub fn deferred_batched_node_selector_failure_does_not_poison_the_same_id_at_another_path(&self) {
        assert_batched_nodes(2);
    }

    fn assert_batched_nodes(&self, fail_argument: Option<i32>) {
        batched_node_fixture(fail_argument).todo!("translate CallExpression at Kotlin line 458");
    }

    pub fn repeated_node_ids_in_a_list_have_independent_deferred_response_paths(&self) {
        batched_node_fixture().todo!("translate CallExpression at Kotlin line 487");
    }

    fn batched_node_fixture(&self, fail_argument: Option<i32>) -> MockTenantModuleBootstrapper { todo!("translate CallExpression at Kotlin line 501") }

    pub fn deferred_field_waits_for_its_checker_without_blocking_initial_data(&self) {
        assert_delayed_field_check(false);
    }

    pub fn late_field_checker_denial_cannot_expose_an_already_resolved_deferred_value(&self) {
        assert_delayed_field_check(true);
    }

    fn assert_delayed_field_check(&self, denied: bool) {
        let finish_check = CompletableDeferred::new();
        let raw_value_ready = CompletableDeferred::new();
        todo!("translate CallExpression at Kotlin line 551").todo!("translate CallExpression at Kotlin line 574");
    }

    pub fn denied_deferred_object_does_not_announce_its_nested_defer(&self) {
        type_checked_fixture().todo!("translate CallExpression at Kotlin line 593");
    }

    pub fn denied_list_item_does_not_retain_deferred_work_while_its_sibling_completes(&self) {
        type_checked_fixture().todo!("translate CallExpression at Kotlin line 604");
    }

    fn type_checked_fixture(&self) -> MockTenantModuleBootstrapper { todo!("translate CallExpression at Kotlin line 620") }

    pub fn deferred_checker_rss_materializes_selective_output_without_leaking_it(&self) {
        let finish_check_data = CompletableDeferred::new();
        todo!("translate CallExpression at Kotlin line 652").todo!("translate CallExpression at Kotlin line 679");
    }

    pub fn initial_resolver_can_require_a_client_deferred_field_without_delivering_it_early(&self) {
        rss_fixture().todo!("translate CallExpression at Kotlin line 692");
    }

    pub fn deferred_rss_reuses_initial_data_and_keeps_argument_variables_separate(&self) {
        rss_fixture().todo!("translate CallExpression at Kotlin line 706");
    }

    pub fn rss_failure_is_attributed_to_the_aliased_deferred_consumer(&self) {
        rss_fixture(2).todo!("translate CallExpression at Kotlin line 720");
    }

    fn rss_fixture(&self, fail_argument: Option<i32>) -> MockTenantModuleBootstrapper { todo!("translate CallExpression at Kotlin line 729") }

    pub fn deferred_parent_rss_and_sibling_local_contexts_remain_isolated(&self) {
        parent_context_fixture().todo!("translate CallExpression at Kotlin line 758");
    }

    pub fn deferred_parent_traversal_preserves_list_item_identity_and_context(&self) {
        parent_context_fixture().todo!("translate CallExpression at Kotlin line 785");
    }

    pub fn deferred_parent_rss_errors_use_the_client_visible_consumer_path(&self) {
        parent_context_fixture(true).todo!("translate CallExpression at Kotlin line 810");
    }

    fn parent_context_fixture(&self, fail_parent: bool) -> MockTenantModuleBootstrapper { todo!("translate CallExpression at Kotlin line 819") }

    pub fn deferred_resolver_starts_a_subquery_after_initial_delivery_with_its_variables_and_request_context(&self) {
        let start_subquery = CompletableDeferred::new();
        let contexts = CopyOnWriteArrayList::new();
        let instrumentation = RecordingInstrumentation::new();
        subquery_fixture(start_subquery, contexts).todo!("translate CallExpression at Kotlin line 886");
        assert_eq!(2, contexts.len());
        assert_same(contexts[0], contexts[1]);
        let subquery_context = instrumentation.field_fetching_contexts.todo!("translate CallExpression at Kotlin line 904");
        assert!(subquery_context.on_dispatched_called.get());
        assert!(subquery_context.on_completed_called.get());
        assert_eq!(None, subquery_context.completed_exception);
    }

    pub fn post_initial_subquery_failure_belongs_to_its_deferred_consumer(&self) {
        let start_subquery = CompletableDeferred::new();
        subquery_fixture(start_subquery, todo!("translate LambdaExpression at Kotlin line 915")).todo!("translate CallExpression at Kotlin line 915");
    }

    pub fn cancelling_deferred_delivery_cancels_an_outstanding_subquery(&self) {
        let start_subquery = CompletableDeferred::new();
        let subquery_started = CompletableDeferred::new();
        let subquery_cancelled = CompletableDeferred::new();
        subquery_fixture(start_subquery, todo!("translate LambdaExpression at Kotlin line 932")).todo!("translate CallExpression at Kotlin line 940");
    }

    fn subquery_fixture(&self, start: CompletableDeferred<()>, contexts: Vec<Option<KotlinAny>>, fetch: Box<dyn Fn(i32) -> i32>) -> MockTenantModuleBootstrapper { todo!("translate CallExpression at Kotlin line 973") }

    pub fn missing_nullable_resolver_output_is_reported_only_in_the_deferred_patch(&self) {
        assert_missing_output(false);
    }

    pub fn missing_non_null_resolver_output_completes_the_defer_with_an_error(&self) {
        assert_missing_output(true);
    }

    fn assert_missing_output(&self, non_null: bool) {
        let value_type = if non_null { "Int!".to_owned() } else { "Int".to_owned() };
        todo!("translate CallExpression at Kotlin line 1018").todo!("translate CallExpression at Kotlin line 1031");
    }

    fn assert_initial(&self, initial: Initial, data: HashMap<String, Option<KotlinAny>>) {
        assert_eq!(data, initial.get_data());
        assert!(initial.errors.is_empty(), initial.errors.to_string());
        assert!(initial.has_next);
    }

    fn updates(&self, results: CollectedResults) -> Vec<Update> {
        let updates = results.updates;
        assert!(updates.is_not_empty());
        assert_false(updates.last().has_next);
        return updates;
    }

    fn assert_no_errors(&self, results: CollectedResults) {
        assert!(results.initial.errors.is_empty());
        todo!("translate ForExpression at Kotlin line 1068");
    }

    fn assert_deferred_error(&self, results: CollectedResults, path: Vec<KotlinAny>, message: String) {
        let errors = updates(results).todo!("translate CallExpression at Kotlin line 1079");
        assert_eq!(1, errors.len(), errors.to_string());
        assert_eq!(path, errors.single().path);
        assert!(errors.single().message.contains(message), errors.single().message);
    }
}

pub struct DeferExecutionTest_GraphQLJsTests {
    pub friends: Inferred,
    pub hero: Inferred,
    pub a: Inferred,
    pub schema: String,
}

impl DeferExecutionTest_GraphQLJsTests {
    pub fn new() -> Self {
        Self { friends: vec![map_of(todo!("translate BinaryExpression at Kotlin line 3469"), todo!("translate BinaryExpression at Kotlin line 3469"), todo!("translate BinaryExpression at Kotlin line 3469")), map_of(todo!("translate BinaryExpression at Kotlin line 3470"), todo!("translate BinaryExpression at Kotlin line 3470"), todo!("translate BinaryExpression at Kotlin line 3470")), map_of(todo!("translate BinaryExpression at Kotlin line 3471"), todo!("translate BinaryExpression at Kotlin line 3471"), todo!("translate BinaryExpression at Kotlin line 3471"))], hero: map_of(todo!("translate BinaryExpression at Kotlin line 3474"), todo!("translate BinaryExpression at Kotlin line 3475"), todo!("translate BinaryExpression at Kotlin line 3476"), todo!("translate BinaryExpression at Kotlin line 3477"), todo!("translate BinaryExpression at Kotlin line 3478"), todo!("translate BinaryExpression at Kotlin line 3479")), a: map_of(todo!("translate BinaryExpression at Kotlin line 3482"), todo!("translate BinaryExpression at Kotlin line 3483")), schema: todo!("translate StringTemplateExpression at Kotlin line 3485").trim_indent() }
    }

    pub fn disabled_framework_flags_do_not_disable_explicit_incremental_execution(&self) {
// REVIEW excluded engine selector:         fixture().assert_query(todo!("translate StringTemplateExpression at Kotlin line 1095").trim_indent(), map_of(todo!("translate BinaryExpression at Kotlin line 1114")), FlagManager::disabled, todo!("translate StringTemplateExpression at Kotlin line 1116").trim_indent());
    }

    pub fn default_defer_flag_permits_single_result_execution_of_deferred_queries(&self) {
        fixture().todo!("translate CallExpression at Kotlin line 1151");
    }

    pub fn initial_response_does_not_wait_for_unrelated_deferred_resolution(&self) {
        let finish_name = CompletableDeferred::new();
        fixture(map_of(todo!("translate BinaryExpression at Kotlin line 1160"))).assert_query(todo!("translate StringTemplateExpression at Kotlin line 1161").trim_indent(), todo!("translate StringTemplateExpression at Kotlin line 1165").trim_indent(), todo!("translate LambdaExpression at Kotlin line 1179"));
        assert!(finish_name.is_completed);
    }

    pub fn defers_a_named_fragment_containing_scalar_fields(&self) {
        fixture().assert_query(todo!("translate StringTemplateExpression at Kotlin line 1190").trim_indent(), todo!("translate StringTemplateExpression at Kotlin line 1201").trim_indent());
    }

    pub fn disables_defer_with_a_false_if_argument(&self) {
        fixture().assert_query(todo!("translate StringTemplateExpression at Kotlin line 1221").trim_indent(), todo!("translate StringTemplateExpression at Kotlin line 1232").trim_indent());
    }

    pub fn keeps_defer_enabled_when_the_nullable_if_variable_is_omitted(&self) {
        fixture().assert_query(todo!("translate StringTemplateExpression at Kotlin line 1245").trim_indent(), todo!("translate StringTemplateExpression at Kotlin line 1256").trim_indent());
    }

    pub fn defers_a_labeled_fragment_at_the_query_root(&self) {
        fixture().assert_query(todo!("translate StringTemplateExpression at Kotlin line 1276").trim_indent(), todo!("translate StringTemplateExpression at Kotlin line 1286").trim_indent());
    }

    pub fn delivers_nullable_errors_in_a_deferred_root_fragment(&self) {
        fixture(map_of(todo!("translate BinaryExpression at Kotlin line 1305"))).assert_query(todo!("translate StringTemplateExpression at Kotlin line 1306").trim_indent(), todo!("translate StringTemplateExpression at Kotlin line 1316").trim_indent());
    }

    pub fn defers_a_fragment_inside_another_deferred_fragment(&self) {
        fixture().assert_query(todo!("translate StringTemplateExpression at Kotlin line 1360").trim_indent(), todo!("translate StringTemplateExpression at Kotlin line 1376").trim_indent(), vec![todo!("translate BinaryExpression at Kotlin line 1397")]);
    }

    pub fn deduplicates_a_fragment_when_its_deferred_spread_comes_first(&self) {
        fixture().assert_query(todo!("translate StringTemplateExpression at Kotlin line 1404").trim_indent(), todo!("translate StringTemplateExpression at Kotlin line 1415").trim_indent());
    }

    pub fn deduplicates_a_fragment_when_its_non_deferred_spread_comes_first(&self) {
        fixture().assert_query(todo!("translate StringTemplateExpression at Kotlin line 1428").trim_indent(), todo!("translate StringTemplateExpression at Kotlin line 1439").trim_indent());
    }

    pub fn defers_an_inline_fragment(&self) {
        fixture().assert_query(todo!("translate StringTemplateExpression at Kotlin line 1452").trim_indent(), todo!("translate StringTemplateExpression at Kotlin line 1462").trim_indent());
    }

    pub fn does_not_announce_an_empty_deferred_fragment(&self) {
        fixture().assert_query(todo!("translate StringTemplateExpression at Kotlin line 1482").trim_indent(), todo!("translate StringTemplateExpression at Kotlin line 1491").trim_indent());
    }

    pub fn emits_children_of_an_empty_deferred_fragment(&self) {
        fixture().assert_query(todo!("translate StringTemplateExpression at Kotlin line 1504").trim_indent(), todo!("translate StringTemplateExpression at Kotlin line 1515").trim_indent());
    }

    pub fn delivers_separate_labeled_fragments_with_different_scalar_fields(&self) {
        fixture().assert_query(todo!("translate StringTemplateExpression at Kotlin line 1535").trim_indent(), todo!("translate StringTemplateExpression at Kotlin line 1547").trim_indent());
    }

    pub fn delivers_different_subfields_of_a_shared_object_in_separate_defers(&self) {
        fixture().assert_query(todo!("translate StringTemplateExpression at Kotlin line 1576").trim_indent(), todo!("translate StringTemplateExpression at Kotlin line 1590").trim_indent());
    }

    pub fn delivers_suspending_subfields_of_a_shared_object_in_separate_defers(&self) {
        fixture(map_of(todo!("translate BinaryExpression at Kotlin line 1621"), todo!("translate BinaryExpression at Kotlin line 1625"))).assert_query(todo!("translate StringTemplateExpression at Kotlin line 1631").trim_indent(), todo!("translate StringTemplateExpression at Kotlin line 1645").trim_indent());
    }

    pub fn delivers_sibling_defers_at_different_response_depths(&self) {
        fixture().assert_query(todo!("translate StringTemplateExpression at Kotlin line 1675").trim_indent(), todo!("translate StringTemplateExpression at Kotlin line 1689").trim_indent());
    }

    pub fn delivers_nested_defers_at_different_response_depths(&self) {
        fixture().assert_query(todo!("translate StringTemplateExpression at Kotlin line 1718").trim_indent(), todo!("translate StringTemplateExpression at Kotlin line 1730").trim_indent());
    }

    pub fn deduplicates_nested_fragments_separately_for_each_list_item(&self) {
        fixture().assert_query(todo!("translate StringTemplateExpression at Kotlin line 1757").trim_indent(), todo!("translate StringTemplateExpression at Kotlin line 1782").trim_indent());
    }

    pub fn deduplicates_fields_already_present_in_the_initial_result(&self) {
        fixture().assert_query(todo!("translate StringTemplateExpression at Kotlin line 1814").trim_indent(), todo!("translate StringTemplateExpression at Kotlin line 1842").trim_indent());
    }

    pub fn deduplicates_fields_already_present_in_a_parent_defer_result(&self) {
        fixture().assert_query(todo!("translate StringTemplateExpression at Kotlin line 1862").trim_indent(), todo!("translate StringTemplateExpression at Kotlin line 1879").trim_indent());
    }

    pub fn deduplicates_fields_across_several_nested_defer_levels(&self) {
        fixture().assert_query(todo!("translate StringTemplateExpression at Kotlin line 1906").trim_indent(), todo!("translate StringTemplateExpression at Kotlin line 1938").trim_indent(), vec![todo!("translate BinaryExpression at Kotlin line 1965"), todo!("translate BinaryExpression at Kotlin line 1966")]);
    }

    pub fn deduplicates_fields_in_different_branches_at_the_same_depth(&self) {
        fixture().assert_query(todo!("translate StringTemplateExpression at Kotlin line 1974").trim_indent(), todo!("translate StringTemplateExpression at Kotlin line 1997").trim_indent(), map_of(todo!("translate BinaryExpression at Kotlin line 2020")));
    }

    pub fn deduplicates_fields_in_different_branches_at_different_depths(&self) {
        fixture().assert_query(todo!("translate StringTemplateExpression at Kotlin line 2027").trim_indent(), todo!("translate StringTemplateExpression at Kotlin line 2055").trim_indent());
    }

    pub fn groups_aliased_fields_by_defer_combination_and_removes_masked_defers(&self) {
        fixture().assert_query(todo!("translate StringTemplateExpression at Kotlin line 2084").trim_indent(), todo!("translate StringTemplateExpression at Kotlin line 2102").trim_indent());
    }

    pub fn handles_nulls_crossing_defer_boundaries_when_the_null_selection_comes_first(&self) {
        fixture().assert_query(todo!("translate StringTemplateExpression at Kotlin line 2132").trim_indent(), todo!("translate StringTemplateExpression at Kotlin line 2155").trim_indent());
    }

    pub fn handles_nulls_crossing_defer_boundaries_when_the_value_selection_comes_first(&self) {
        fixture().assert_query(todo!("translate StringTemplateExpression at Kotlin line 2217").trim_indent(), todo!("translate StringTemplateExpression at Kotlin line 2240").trim_indent());
    }

    pub fn completes_multiple_failing_deferred_groups_with_their_own_errors(&self) {
        fixture().assert_query(todo!("translate StringTemplateExpression at Kotlin line 2303").trim_indent(), todo!("translate StringTemplateExpression at Kotlin line 2313").trim_indent());
    }

    pub fn reports_one_completion_when_several_field_groups_fail_for_the_same_fragment(&self) {
        fixture().todo!("translate CallExpression at Kotlin line 2330");
    }

    pub fn discards_deferred_work_below_an_object_nulled_in_the_initial_result(&self) {
        fixture().assert_query(todo!("translate StringTemplateExpression at Kotlin line 2379").trim_indent(), todo!("translate StringTemplateExpression at Kotlin line 2391").trim_indent());
    }

    pub fn allows_null_bubbling_within_a_deferred_result(&self) {
        fixture().assert_query(todo!("translate StringTemplateExpression at Kotlin line 2412").trim_indent(), todo!("translate StringTemplateExpression at Kotlin line 2422").trim_indent());
    }

    pub fn deduplicates_list_fields(&self) {
        fixture().assert_query(todo!("translate StringTemplateExpression at Kotlin line 2463").trim_indent(), todo!("translate StringTemplateExpression at Kotlin line 2477").trim_indent());
    }

    pub fn deduplicates_a_list_returned_by_a_suspending_resolver(&self) {
        fixture(map_of(todo!("translate BinaryExpression at Kotlin line 2492"))).assert_query(todo!("translate StringTemplateExpression at Kotlin line 2498").trim_indent(), todo!("translate StringTemplateExpression at Kotlin line 2512").trim_indent());
    }

    pub fn deduplicates_an_empty_list_returned_by_a_suspending_resolver(&self) {
        fixture(map_of(todo!("translate BinaryExpression at Kotlin line 2527"))).assert_query(todo!("translate StringTemplateExpression at Kotlin line 2533").trim_indent(), todo!("translate StringTemplateExpression at Kotlin line 2547").trim_indent());
    }

    pub fn delivers_distinct_deferred_list_subfields_with_item_subpaths(&self) {
        fixture().assert_query(todo!("translate StringTemplateExpression at Kotlin line 2560").trim_indent(), todo!("translate StringTemplateExpression at Kotlin line 2574").trim_indent());
    }

    pub fn deduplicates_empty_lists(&self) {
        fixture(self.hero + (todo!("translate BinaryExpression at Kotlin line 2597"))).assert_query(todo!("translate StringTemplateExpression at Kotlin line 2598").trim_indent(), todo!("translate StringTemplateExpression at Kotlin line 2612").trim_indent());
    }

    pub fn deduplicates_null_objects(&self) {
        fixture(self.hero + (todo!("translate BinaryExpression at Kotlin line 2624"))).assert_query(todo!("translate StringTemplateExpression at Kotlin line 2625").trim_indent(), todo!("translate StringTemplateExpression at Kotlin line 2639").trim_indent());
    }

    pub fn deduplicates_an_object_returned_by_a_suspending_resolver(&self) {
        fixture(map_of(todo!("translate BinaryExpression at Kotlin line 2653"))).assert_query(todo!("translate StringTemplateExpression at Kotlin line 2659").trim_indent(), todo!("translate StringTemplateExpression at Kotlin line 2673").trim_indent());
    }

    pub fn delivers_nullable_resolver_errors_in_the_deferred_patch(&self) {
        fixture(map_of(todo!("translate BinaryExpression at Kotlin line 2685"))).assert_query(todo!("translate StringTemplateExpression at Kotlin line 2686").trim_indent(), todo!("translate StringTemplateExpression at Kotlin line 2697").trim_indent());
    }

    pub fn reports_deferred_non_null_violations_on_completion(&self) {
        fixture().assert_query(todo!("translate StringTemplateExpression at Kotlin line 2742").trim_indent(), todo!("translate StringTemplateExpression at Kotlin line 2753").trim_indent());
    }

    pub fn discards_deferred_work_after_an_initial_non_null_violation(&self) {
        fixture().assert_query(todo!("translate StringTemplateExpression at Kotlin line 2790").trim_indent(), todo!("translate StringTemplateExpression at Kotlin line 2801").trim_indent());
    }

    pub fn reports_suspending_non_null_violations_on_completion(&self) {
        fixture(map_of(todo!("translate BinaryExpression at Kotlin line 2822"))).assert_query(todo!("translate StringTemplateExpression at Kotlin line 2828").trim_indent(), todo!("translate StringTemplateExpression at Kotlin line 2839").trim_indent());
    }

    pub fn delivers_a_suspending_parent_before_its_deferred_list_items(&self) {
        fixture(map_of(todo!("translate BinaryExpression at Kotlin line 2877"))).assert_query(todo!("translate StringTemplateExpression at Kotlin line 2883").trim_indent(), todo!("translate StringTemplateExpression at Kotlin line 2900").trim_indent(), vec![todo!("translate BinaryExpression at Kotlin line 2929")]);
    }

    pub fn delivers_a_synchronous_parent_before_its_deferred_list_items(&self) {
        fixture().assert_query(todo!("translate StringTemplateExpression at Kotlin line 2936").trim_indent(), todo!("translate StringTemplateExpression at Kotlin line 2953").trim_indent(), vec![todo!("translate BinaryExpression at Kotlin line 2982")]);
    }

    pub fn discards_deferred_work_for_a_nulled_item_in_a_suspending_list(&self) {
        fixture(map_of(todo!("translate BinaryExpression at Kotlin line 2991"), todo!("translate BinaryExpression at Kotlin line 2995"))).assert_query(todo!("translate StringTemplateExpression at Kotlin line 3001").trim_indent(), todo!("translate StringTemplateExpression at Kotlin line 3014").trim_indent());
    }

    pub fn keeps_deferred_data_out_of_the_initial_response_while_initial_fields_suspend(&self) {
        let id_started = CompletableDeferred::new();
        let finish_id = CompletableDeferred::new();
        fixture(map_of(todo!("translate BinaryExpression at Kotlin line 3041"), todo!("translate BinaryExpression at Kotlin line 3046"))).assert_query(todo!("translate StringTemplateExpression at Kotlin line 3051").trim_indent(), todo!("translate StringTemplateExpression at Kotlin line 3062").trim_indent(), todo!("translate LambdaExpression at Kotlin line 3076"));
    }

    pub fn delivers_nested_defers_only_after_their_parent_data(&self) {
        let slow_field = CompletableDeferred::new();
        fixture(map_of(todo!("translate BinaryExpression at Kotlin line 3088"), todo!("translate BinaryExpression at Kotlin line 3089"), todo!("translate BinaryExpression at Kotlin line 3092"))).assert_query(todo!("translate StringTemplateExpression at Kotlin line 3097").trim_indent(), todo!("translate StringTemplateExpression at Kotlin line 3120").trim_indent(), todo!("translate LambdaExpression at Kotlin line 3157"));
    }

    pub fn deduplicates_shared_fields_independently_of_sibling_resolver_timing(&self) {
        let finish_c = CompletableDeferred::new();
        let c_calls = AtomicInteger::new();
        fixture(map_of(todo!("translate BinaryExpression at Kotlin line 3169"), todo!("translate BinaryExpression at Kotlin line 3174"))).assert_query(todo!("translate StringTemplateExpression at Kotlin line 3179").trim_indent(), todo!("translate StringTemplateExpression at Kotlin line 3202").trim_indent(), map_of(todo!("translate BinaryExpression at Kotlin line 3237")), todo!("translate LambdaExpression at Kotlin line 3238"));
        assert_eq!(1, c_calls.get());
    }

    pub fn suppresses_a_null_patch_that_would_overwrite_delivered_data(&self) {
        let finish_error = CompletableDeferred::new();
        let mut successful_group_id: String;
        fixture(map_of(todo!("translate BinaryExpression at Kotlin line 3251"))).assert_query(todo!("translate StringTemplateExpression at Kotlin line 3257").trim_indent(), todo!("translate StringTemplateExpression at Kotlin line 3280").trim_indent(), todo!("translate LambdaExpression at Kotlin line 3341"), todo!("translate LambdaExpression at Kotlin line 3344"));
        assert!(finish_error.is_completed);
    }

    pub fn shared_fields_can_change_delivery_groups_when_a_sibling_defer_fails(&self) {
        todo!("translate ForExpression at Kotlin line 3355");
    }

    fn fixture(&self, hero: HashMap<String, Option<KotlinAny>>, a: HashMap<String, Option<KotlinAny>>, resolvers: HashMap<(String, String), Box<dyn Fn() -> Option<KotlinAny>>>) -> EngineTestModule { todo!("translate CallExpression at Kotlin line 3408") }

// REVIEW excluded engine selector:     fn assert_query(&self, query: String, expected: String, variables: HashMap<String, Option<KotlinAny>>, flag_manager: FlagManager, delivery_order: Vec<(Vec<KotlinAny>, Vec<KotlinAny>)>, shared_fields: HashMap<Vec<KotlinAny>, HashSet<String>>, on_initial: Box<dyn Fn(Initial) -> ()>, on_update: Box<dyn Fn(Update) -> ()>, control: Inferred) -> Inferred { todo!("translate CallExpression at Kotlin line 3449") }
}
