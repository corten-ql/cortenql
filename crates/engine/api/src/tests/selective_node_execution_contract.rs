// Draft only. Source core/engine/api/src/testFixtures/kotlin/viaduct/engine/runtime/execution/SelectiveNodeExecutionContract.kt
use std::collections::{HashMap, HashSet};
use vd_engine_wiring::engine_configuration::EngineConfiguration;
use crate::engine_object_data::EngineObjectData;
use crate::engine_selection_set::EngineSelectionSet;
use crate::execution_attribution::ExecutionAttribution;
use crate::node_engine_object_data::NodeEngineObjectData;
use crate::instrument_node_fetching_parameters::InstrumentNodeFetchingParameters;
use crate::viaduct_resolver_instrumentation::ResolverFunction;
use crate::viaduct_resolver_instrumentation::ViaductResolverInstrumentation;
use crate::tests::mocks::MockFieldUnbatchedResolverExecutor;
use crate::tests::mocks::MockTenantModuleBootstrapper;
use crate::tests::mocks::create_engine_object_data;
use crate::tests::mocks::create_rss;
use crate::tests::feature_test::feature_test_default;
use crate::tests::feature_test::fetch_as;
use vd_service_api::global_id_codec_default::GlobalIDCodecDefault;

// Kotlin line 31
pub trait SelectiveNodeExecutionContract {
    fn simple_selective_node(&self) {
        todo!("translate CallExpression at Kotlin line 34").to_engine_test_module().todo!("translate CallExpression at Kotlin line 61");
    }
    fn list_of_selective_nodes(&self) {
        todo!("translate CallExpression at Kotlin line 68").to_engine_test_module().todo!("translate CallExpression at Kotlin line 100");
    }
    fn nested_list_of_selective_nodes(&self) {
        todo!("translate CallExpression at Kotlin line 107").to_engine_test_module().todo!("translate CallExpression at Kotlin line 145");
    }
    fn same_node_resolves_different_fields(&self) {
        todo!("translate CallExpression at Kotlin line 153").to_engine_test_module().todo!("translate CallExpression at Kotlin line 201");
    }
    fn aliased_rss_reads_node_field(&self) {
        todo!("translate CallExpression at Kotlin line 209").to_engine_test_module().todo!("translate CallExpression at Kotlin line 238");
    }
    fn batched_selective_node_cache_distinguishes_nested_selections_across_query_paths(&self) {
        let bar_resolver_selections = HashSet::new();
        todo!("translate CallExpression at Kotlin line 248").to_engine_test_module().todo!("translate CallExpression at Kotlin line 324");
        assert_eq!(set_of(set_of("x".to_owned()), set_of("y".to_owned())), bar_resolver_selections);
    }
    fn cached_node_can_fetch_omitted_id(&self) {
        todo!("translate CallExpression at Kotlin line 376").to_engine_test_module().todo!("translate CallExpression at Kotlin line 407");
    }
    fn covered_nested_rss_reuses_node_source(&self) {
        let foo_calls = AtomicInteger::new();
        todo!("translate CallExpression at Kotlin line 426").to_engine_test_module().todo!("translate CallExpression at Kotlin line 465");
        assert_eq!(1, foo_calls.get());
    }
    fn deep_recursive_node_failure_is_attributed_to_rss_consumer(&self) {
        todo!("translate CallExpression at Kotlin line 475").to_engine_test_module().todo!("translate CallExpression at Kotlin line 518");
    }
    fn deeper_overlapping_recursive_selection_is_retained(&self) {
        todo!("translate CallExpression at Kotlin line 538").to_engine_test_module().todo!("translate CallExpression at Kotlin line 581");
    }
    fn field_checker_denial_after_selective_node_materialization_is_reported(&self) {
        let checker_calls = AtomicInteger::new();
        todo!("translate CallExpression at Kotlin line 591").to_engine_test_module().todo!("translate CallExpression at Kotlin line 623");
        assert_eq!(1, checker_calls.get());
    }
    fn fragment_on_other_node_type_is_ignored(&self) {
        todo!("translate CallExpression at Kotlin line 649").to_engine_test_module().todo!("translate CallExpression at Kotlin line 673");
    }
    fn fully_skipped_node_selections_still_resolve_rss_reads(&self) {
        let y_requests = AtomicInteger::new();
        todo!("translate CallExpression at Kotlin line 696").to_engine_test_module().todo!("translate CallExpression at Kotlin line 727");
        assert!(y_requests.get() > 0);
    }
    fn initial_selective_node_materialization_instruments_resolver_once(&self) {
        let node_executions = AtomicInteger::new();
        let instrumented_node_executions = AtomicInteger::new();
        let instrumentation = todo!("translate ObjectLiteralExpression at Kotlin line 745");
        todo!("translate CallExpression at Kotlin line 759").to_engine_test_module().todo!("translate CallExpression at Kotlin line 775");
        assert_eq!(1, node_executions.get());
        assert_eq!(1, instrumented_node_executions.get());
    }
    fn merged_node_field_occurrences_resolve_once_with_unioned_selections(&self) {
        let node_calls = AtomicInteger::new();
        let mut node_selections: Option<EngineSelectionSet> = None;
        todo!("translate CallExpression at Kotlin line 793").to_engine_test_module().todo!("translate CallExpression at Kotlin line 816");
        assert_eq!(1, node_calls.get());
        assert_eq!(set_of("x".to_owned(), "y".to_owned()), check_not_null(node_selections).selections().todo!("translate CallExpression at Kotlin line 822").to_set());
    }
    fn node_materializes_embedded_list_items(&self) {
        todo!("translate CallExpression at Kotlin line 827").to_engine_test_module().todo!("translate CallExpression at Kotlin line 863");
    }
    fn node_resolver_hydrates_unselected_fields_in_its_output_selection_set(&self) {
        let node_calls = AtomicInteger::new();
        todo!("translate CallExpression at Kotlin line 873").to_engine_test_module().todo!("translate CallExpression at Kotlin line 896");
        assert_eq!(1, node_calls.get());
    }
    fn node_selected_in_rss_is_not_shadowed_by_node_plan_under_skipped_rss(&self) {
        todo!("translate CallExpression at Kotlin line 905").to_engine_test_module().todo!("translate CallExpression at Kotlin line 943");
    }
    fn node_surplus_does_not_override_field_resolver_ownership(&self) {
        todo!("translate CallExpression at Kotlin line 957").to_engine_test_module().todo!("translate CallExpression at Kotlin line 974");
    }
    fn query_node_fields_dispatch_concrete_selective_resolvers(&self) {
        let foo_id = GlobalIDCodecDefault::serialize("Foo".to_owned(), "id".to_owned());
        let bar_id = GlobalIDCodecDefault::serialize("Bar".to_owned(), "id".to_owned());
        todo!("translate CallExpression at Kotlin line 985").to_engine_test_module().todo!("translate CallExpression at Kotlin line 1028");
    }
    fn query_node_type_checker_materializes_checker_field(&self) {
        let foo_id = GlobalIDCodecDefault::serialize("Foo".to_owned(), "id".to_owned());
        todo!("translate CallExpression at Kotlin line 1063").to_engine_test_module().todo!("translate CallExpression at Kotlin line 1080");
    }
    fn recursive_rss_is_materialized(&self) {
        todo!("translate CallExpression at Kotlin line 1088").to_engine_test_module().todo!("translate CallExpression at Kotlin line 1130");
    }
    fn recursive_self_reference_reuses_covering_node_cache_entry(&self) {
        let node_calls = AtomicInteger::new();
        todo!("translate CallExpression at Kotlin line 1140").to_engine_test_module().todo!("translate CallExpression at Kotlin line 1163");
        assert_eq!(1, node_calls.get());
    }
    fn returned_nested_rss_coverage_reuses_node_source(&self) {
        let foo_calls = AtomicInteger::new();
        todo!("translate CallExpression at Kotlin line 1175").to_engine_test_module().todo!("translate CallExpression at Kotlin line 1210");
        assert_eq!(1, foo_calls.get());
    }
    fn same_node_lists_resolve_different_fields(&self) {
        todo!("translate CallExpression at Kotlin line 1220").to_engine_test_module().todo!("translate CallExpression at Kotlin line 1282");
    }
    fn selective_field_can_return_selective_node(&self) {
        todo!("translate CallExpression at Kotlin line 1290").to_engine_test_module().todo!("translate CallExpression at Kotlin line 1325");
    }
    fn selective_node_materialization_does_not_repeat_type_checker(&self) {
        let foo_checker_calls = AtomicInteger::new();
        todo!("translate CallExpression at Kotlin line 1335").to_engine_test_module().todo!("translate CallExpression at Kotlin line 1371");
        assert_eq!(1, foo_checker_calls.get());
    }
    fn skipped_node_plan_does_not_shadow_rss(&self) {
        todo!("translate CallExpression at Kotlin line 1381").to_engine_test_module().todo!("translate CallExpression at Kotlin line 1422");
    }
    fn statically_skipped_fragment_does_not_shadow_active_fragment_during_node_materialization(&self) {
        todo!("translate CallExpression at Kotlin line 1436").to_engine_test_module().todo!("translate CallExpression at Kotlin line 1483");
    }
    fn type_checker_aliases_field_from_selective_node_list(&self) {
        todo!("translate CallExpression at Kotlin line 1491").to_engine_test_module().todo!("translate CallExpression at Kotlin line 1528");
    }
    fn type_checker_failure_after_selective_node_materialization_is_reported(&self) {
        todo!("translate CallExpression at Kotlin line 1536").to_engine_test_module().todo!("translate CallExpression at Kotlin line 1563");
    }
    fn type_checker_query_rss_does_not_rematerialize_node_recursively(&self) {
        todo!("translate CallExpression at Kotlin line 1580").to_engine_test_module().todo!("translate CallExpression at Kotlin line 1602");
    }
    fn type_checker_reads_multiple_node_fields(&self) {
        todo!("translate CallExpression at Kotlin line 1610").to_engine_test_module().todo!("translate CallExpression at Kotlin line 1643");
    }
    fn initial_materialization_resolves_node_reference(&self) {
        let mut node_reference: NodeEngineObjectData;
        todo!("translate CallExpression at Kotlin line 1657").to_engine_test_module().todo!("translate CallExpression at Kotlin line 1674");
        todo!("translate CallExpression at Kotlin line 1679");
    }
    fn reused_node_reference_resolves_newly_selected_fields(&self) {
        let mut node_reference: Option<NodeEngineObjectData> = None;
        todo!("translate CallExpression at Kotlin line 1689").to_engine_test_module().todo!("translate CallExpression at Kotlin line 1737");
        todo!("translate CallExpression at Kotlin line 1742");
    }
    fn node_selected_in_rss_is_not_shadowed_by_skipped_fragment_in_another_rss(&self) {
        todo!("translate CallExpression at Kotlin line 1750").to_engine_test_module().todo!("translate CallExpression at Kotlin line 1813");
    }
    fn nested_rss_coverage_reaches_the_selective_node_source(&self) -> Inferred { run_nested_rss_coverage_of_selective_node() }
    fn run_nested_rss_coverage_of_selective_node(&self, foo_calls: AtomicInteger) {
        todo!("translate CallExpression at Kotlin line 1823").to_engine_test_module().todo!("translate CallExpression at Kotlin line 1862");
    }
    fn surplus_coverage_uses_values_from_the_first_covering_result(&self) {
        let result_number = AtomicInteger::new();
        let first_result_consumed = CompletableDeferred::new();
        todo!("translate CallExpression at Kotlin line 1873").to_engine_test_module().todo!("translate CallExpression at Kotlin line 1920");
    }
    fn changed_embedded_list_size_leaves_unmatched_items_unresolved(&self) {
        todo!("translate CallExpression at Kotlin line 1928").to_engine_test_module().todo!("translate CallExpression at Kotlin line 1966");
    }
    fn embedded_list_item_type_changes_during_refetch_report_a_field_error(&self) {
        todo!("translate CallExpression at Kotlin line 1987").to_engine_test_module().todo!("translate CallExpression at Kotlin line 2026");
    }
    fn client_and_rss_arguments_remain_isolated(&self) {
        todo!("translate CallExpression at Kotlin line 2049").to_engine_test_module().todo!("translate CallExpression at Kotlin line 2077");
    }
    fn rss_variable_failure_reports_a_field_error(&self) {
        todo!("translate CallExpression at Kotlin line 2087").to_engine_test_module().todo!("translate CallExpression at Kotlin line 2120");
    }
    fn embedded_node_materialization_preserves_ancestor_argument_variables(&self) {
        todo!("translate CallExpression at Kotlin line 2139").to_engine_test_module().todo!("translate CallExpression at Kotlin line 2181");
    }
    fn node_owned_sibling_supplies_required_rss_variable(&self) {
        todo!("translate CallExpression at Kotlin line 2191").to_engine_test_module().todo!("translate CallExpression at Kotlin line 2241");
    }
    fn embedded_node_materialization_preserves_fragment_argument_variables(&self) {
        todo!("translate CallExpression at Kotlin line 2249").to_engine_test_module().todo!("translate CallExpression at Kotlin line 2294");
    }
    fn type_changes_during_refetch_report_a_field_error(&self) {
        todo!("translate CallExpression at Kotlin line 2312").to_engine_test_module().todo!("translate CallExpression at Kotlin line 2339");
    }
    fn inconsistent_resolver_exceptions(&self) {
        let foo_calls = AtomicInteger::new();
        todo!("translate CallExpression at Kotlin line 2361").to_engine_test_module().todo!("translate CallExpression at Kotlin line 2395");
        assert_eq!(2, foo_calls.get());
    }
    fn nested_object_type_changes_during_refetch_report_a_field_error(&self) {
        todo!("translate CallExpression at Kotlin line 2416").to_engine_test_module().todo!("translate CallExpression at Kotlin line 2454");
    }
    fn malformed_nested_object_during_refetch_reports_a_field_error(&self) {
        todo!("translate CallExpression at Kotlin line 2477").to_engine_test_module().todo!("translate CallExpression at Kotlin line 2511");
    }
    fn node_fetch_instrumentation_covers_required_fields(&self) {
        let instrumentation = RecordingInstrumentation::new();
        todo!("translate CallExpression at Kotlin line 2534").to_engine_test_module().todo!("translate CallExpression at Kotlin line 2565");
        let foo_node_fetching_contexts = instrumentation.node_fetching_contexts.todo!("translate CallExpression at Kotlin line 2576");
        assert_eq!(2, foo_node_fetching_contexts.len());
        todo!("translate CallExpression at Kotlin line 2581");
        todo!("translate CallExpression at Kotlin line 2584");
        assert_eq!(set_of(ExecutionAttribution::type_::operation, ExecutionAttribution::type_::resolver), foo_node_fetching_contexts.todo!("translate CallExpression at Kotlin line 2591").to_set());
    }
    fn mat_backed_traversal_keeps_the_node_reference_as_its_source(&self) {
        let instrumentation = RecordingInstrumentation::new();
        let mut node_reference: KotlinAny;
        todo!("translate CallExpression at Kotlin line 2601").to_engine_test_module().todo!("translate CallExpression at Kotlin line 2619");
        let x_environment = instrumentation.data_fetching_environments.todo!("translate CallExpression at Kotlin line 2628");
        assert_same(node_reference, x_environment.get_source());
    }
    fn node_refetch_failure_completes_instrumentation_with_error(&self) {
        let instrumentation = RecordingInstrumentation::new();
        todo!("translate CallExpression at Kotlin line 2638").to_engine_test_module().todo!("translate CallExpression at Kotlin line 2663");
        let foo_contexts = instrumentation.node_fetching_contexts.todo!("translate CallExpression at Kotlin line 2683");
        assert_eq!(2, foo_contexts.len());
        assert_eq!(1, foo_contexts.todo!("translate CallExpression at Kotlin line 2687"));
        assert!(foo_contexts.todo!("translate CallExpression at Kotlin line 2690").todo!("translate CallExpression at Kotlin line 2691"));
    }
    fn whole_batch_exception_is_reported_for_every_selector(&self) {
        let batches = vec![];
        todo!("translate CallExpression at Kotlin line 2699").to_engine_test_module().todo!("translate CallExpression at Kotlin line 2737");
        assert_eq!(vec![vec!["a".to_owned(), "b".to_owned()], vec!["nested-a".to_owned(), "nested-b".to_owned()]], batches);
    }
    fn selective_node_resolver_can_run_a_subquery(&self) -> Inferred { run_selective_node_resolver_subquery() }
    fn run_selective_node_resolver_subquery(&self, node_calls: AtomicInteger) {
        todo!("translate CallExpression at Kotlin line 2769").to_engine_test_module().todo!("translate CallExpression at Kotlin line 2804");
    }
    fn rss_preserves_resolver_directives(&self) {
        todo!("translate CallExpression at Kotlin line 2812").to_engine_test_module().todo!("translate CallExpression at Kotlin line 2842");
    }
    fn resolver_reads_its_selective_node_parent(&self) {
        todo!("translate CallExpression at Kotlin line 2850").to_engine_test_module().todo!("translate CallExpression at Kotlin line 2885");
    }
    fn each_list_item_resolver_reads_its_own_selective_node_parent(&self) {
        todo!("translate CallExpression at Kotlin line 2893").to_engine_test_module().todo!("translate CallExpression at Kotlin line 2933");
    }
    fn aliased_selections_of_a_selective_node_preserve_parent_traversal(&self) {
        todo!("translate CallExpression at Kotlin line 2941").to_engine_test_module().todo!("translate CallExpression at Kotlin line 2980");
    }
    fn variable_rss_does_not_use_skipped_child_object_plan(&self) {
        todo!("translate CallExpression at Kotlin line 2988").to_engine_test_module().todo!("translate CallExpression at Kotlin line 3057");
    }
}
