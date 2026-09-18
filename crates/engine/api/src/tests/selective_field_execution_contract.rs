// Draft only. Source core/engine/api/src/testFixtures/kotlin/viaduct/engine/runtime/execution/SelectiveFieldExecutionContract.kt
use std::collections::{HashMap, HashSet};
use vd_engine_wiring::engine_configuration::EngineConfiguration;
use crate::engine_object_data::EngineObjectData;
use crate::tests::mocks::MockFieldBatchResolverExecutor;
use crate::tests::mocks::MockFieldUnbatchedResolverExecutor;
use crate::tests::mocks::MockTenantModuleBootstrapper;
use crate::tests::mocks::create_engine_object_data;
use crate::tests::mocks::create_rss;
use crate::tests::feature_test::feature_test_default;
use crate::tests::feature_test::fetch_as;
use crate::field_selectivity_provider::FieldSelectivityProvider;

// Kotlin line 27
pub trait SelectiveFieldExecutionContract {
    fn selective_field_config(&self) -> EngineConfiguration { EngineConfiguration::feature_test_default }
    fn nested_typename_is_available_when_selective_resolver_omits_it(&self) {
        todo!("translate CallExpression at Kotlin line 33").to_engine_test_module().todo!("translate CallExpression at Kotlin line 54");
    }
    fn multiple_query_selections_on_selective_field(&self) {
        todo!("translate CallExpression at Kotlin line 62").to_engine_test_module().todo!("translate CallExpression at Kotlin line 88");
    }
    fn selective_resolver_materializes_list_items(&self) {
        todo!("translate CallExpression at Kotlin line 96").to_engine_test_module().todo!("translate CallExpression at Kotlin line 132");
    }
    fn selective_resolver_materializes_nested_list_items(&self) {
        todo!("translate CallExpression at Kotlin line 140").to_engine_test_module().todo!("translate CallExpression at Kotlin line 183");
    }
    fn rss_selects_sibling_fields_on_selective_object(&self) {
        todo!("translate CallExpression at Kotlin line 191").to_engine_test_module().todo!("translate CallExpression at Kotlin line 222");
    }
    fn selective_resolver_is_run_once_for_simple_queries(&self) {
        let foo_calls = AtomicInteger::new();
        todo!("translate CallExpression at Kotlin line 232").to_engine_test_module().todo!("translate CallExpression at Kotlin line 250");
        assert_eq!(1, foo_calls.get());
    }
    fn field_selectivity_provider_enables_selective_execution(&self) {
        todo!("translate CallExpression at Kotlin line 260").to_engine_test_module().todo!("translate CallExpression at Kotlin line 307");
    }
    fn statically_skipped_fragment_spread_does_not_shadow_spreads_of_the_same_fragment(&self) {
        todo!("translate CallExpression at Kotlin line 325").to_engine_test_module().todo!("translate CallExpression at Kotlin line 351");
    }
    fn fully_skipped_selective_field_still_resolves_rss_reads(&self) {
        todo!("translate CallExpression at Kotlin line 363").to_engine_test_module().todo!("translate CallExpression at Kotlin line 427");
    }
    fn concrete_field_resolves_after_typename(&self) {
        todo!("translate CallExpression at Kotlin line 443").to_engine_test_module().todo!("translate CallExpression at Kotlin line 476");
    }
    fn materialization_preserves_client_directive_variables(&self) {
        todo!("translate CallExpression at Kotlin line 484").to_engine_test_module().todo!("translate CallExpression at Kotlin line 524");
    }
    fn aliased_rss_reads_materialized_value_by_schema_field_name(&self) {
        todo!("translate CallExpression at Kotlin line 542").to_engine_test_module().todo!("translate CallExpression at Kotlin line 573");
    }
    fn initially_null_selective_result_is_not_rematerialized(&self) {
        let foo_calls = AtomicInteger::new();
        todo!("translate CallExpression at Kotlin line 583").to_engine_test_module().todo!("translate CallExpression at Kotlin line 608");
        assert_eq!(1, foo_calls.get());
    }
    fn selective_child_object_can_read_its_non_selective_parent(&self) {
        todo!("translate CallExpression at Kotlin line 618").to_engine_test_module().todo!("translate CallExpression at Kotlin line 653");
    }
    fn selective_list_item_can_read_its_non_selective_parent(&self) {
        todo!("translate CallExpression at Kotlin line 661").to_engine_test_module().todo!("translate CallExpression at Kotlin line 696");
    }
    fn parent_traversal_resolves_a_selective_child_field(&self) {
        todo!("translate CallExpression at Kotlin line 704").to_engine_test_module().todo!("translate CallExpression at Kotlin line 757");
    }
    fn non_selective_resolver_restores_parent_traversal_below_selective_ancestor(&self) {
        todo!("translate CallExpression at Kotlin line 765").to_engine_test_module().todo!("translate CallExpression at Kotlin line 809");
    }
    fn covered_nested_rss_reuses_selective_source(&self) {
        let foo_calls = AtomicInteger::new();
        todo!("translate CallExpression at Kotlin line 819").to_engine_test_module().todo!("translate CallExpression at Kotlin line 854");
        assert_eq!(1, foo_calls.get());
    }
    fn null_list_items_remain_null_while_siblings_rematerialize(&self) {
        todo!("translate CallExpression at Kotlin line 864").to_engine_test_module().todo!("translate CallExpression at Kotlin line 907");
    }
    fn one_level_nested_rss_rematerializes_selective_parent(&self) {
        todo!("translate CallExpression at Kotlin line 915").to_engine_test_module().todo!("translate CallExpression at Kotlin line 948");
    }
    fn partial_rss_coverage_within_a_list_item_type_rematerializes_every_item_of_that_type(&self) {
        todo!("translate CallExpression at Kotlin line 956").to_engine_test_module().todo!("translate CallExpression at Kotlin line 998");
    }
    fn recursive_rss_is_materialized(&self) {
        todo!("translate CallExpression at Kotlin line 1006").to_engine_test_module().todo!("translate CallExpression at Kotlin line 1052");
    }
    fn resolver_hydrates_unselected_fields_in_its_output_selection_set(&self) {
        let initial_foo_call = AtomicBoolean::new(true);
        todo!("translate CallExpression at Kotlin line 1062").to_engine_test_module().todo!("translate CallExpression at Kotlin line 1089");
    }
    fn returned_nested_rss_coverage_reuses_selective_source(&self) {
        let foo_calls = AtomicInteger::new();
        todo!("translate CallExpression at Kotlin line 1099").to_engine_test_module().todo!("translate CallExpression at Kotlin line 1130");
        assert_eq!(1, foo_calls.get());
    }
    fn selective_field_is_skipped_in_rss_but_selected_in_query(&self) {
        todo!("translate CallExpression at Kotlin line 1149").to_engine_test_module().todo!("translate CallExpression at Kotlin line 1198");
    }
    fn selective_field_resolver_materialization_does_not_repeat_type_checker(&self) {
        let foo_checker_calls = AtomicInteger::new();
        todo!("translate CallExpression at Kotlin line 1216").to_engine_test_module().todo!("translate CallExpression at Kotlin line 1255");
        assert_eq!(1, foo_checker_calls.get());
    }
    fn type_checker_aliases_field_from_selective_list(&self) {
        let bar_checker_calls = AtomicInteger::new();
        todo!("translate CallExpression at Kotlin line 1267").to_engine_test_module().todo!("translate CallExpression at Kotlin line 1298");
        assert_eq!(2, bar_checker_calls.get());
    }
    fn type_checker_failure_after_selective_materialization_is_reported(&self) {
        todo!("translate CallExpression at Kotlin line 1316").to_engine_test_module().todo!("translate CallExpression at Kotlin line 1346");
    }
    fn type_checker_query_rss_does_not_rematerialize_selective_field_recursively(&self) {
        todo!("translate CallExpression at Kotlin line 1363").to_engine_test_module().todo!("translate CallExpression at Kotlin line 1399");
    }
    fn selective_field_skipped_in_query_is_selected_in_rss(&self) {
        todo!("translate CallExpression at Kotlin line 1416").to_engine_test_module().todo!("translate CallExpression at Kotlin line 1459");
    }
    fn selective_field_is_selected_in_one_rss_but_in_a_skipped_fragment_in_another_rss(&self) {
        todo!("translate CallExpression at Kotlin line 1489").to_engine_test_module().todo!("translate CallExpression at Kotlin line 1575");
    }
    fn surplus_coverage_uses_values_from_the_first_covering_result(&self) {
        let result_number = AtomicInteger::new();
        let first_result_consumed = CompletableDeferred::new();
        todo!("translate CallExpression at Kotlin line 1586").to_engine_test_module().todo!("translate CallExpression at Kotlin line 1635");
    }
    fn nested_rss_coverage_reaches_the_selective_source(&self) -> Inferred { run_nested_rss_coverage_of_selective_source() }
    fn run_nested_rss_coverage_of_selective_source(&self, foo_calls: AtomicInteger) {
        todo!("translate CallExpression at Kotlin line 1645").to_engine_test_module().todo!("translate CallExpression at Kotlin line 1682");
    }
    fn recursive_selective_batching_field_supplies_its_own_rss(&self) {
        todo!("translate CallExpression at Kotlin line 1690").to_engine_test_module().todo!("translate CallExpression at Kotlin line 1728");
    }
    fn partial_rss_coverage_across_list_item_types_rematerializes_only_uncovered_types(&self) {
        todo!("translate CallExpression at Kotlin line 1736").to_engine_test_module().todo!("translate CallExpression at Kotlin line 1788");
    }
    fn list_size_changes_across_materializations_leave_unmatched_items_unresolved(&self) {
        todo!("translate CallExpression at Kotlin line 1797").to_engine_test_module().todo!("translate CallExpression at Kotlin line 1837");
    }
    fn nested_list_item_type_changes_across_materializations_report_a_field_error(&self) {
        todo!("translate CallExpression at Kotlin line 1858").to_engine_test_module().todo!("translate CallExpression at Kotlin line 1899");
    }
    fn rss_aliases_with_different_arguments_remain_isolated_across_materializations(&self) {
        todo!("translate CallExpression at Kotlin line 1922").to_engine_test_module().todo!("translate CallExpression at Kotlin line 1965");
    }
    fn rss_variables_resolver_failure_during_rematerialization_reports_a_field_error(&self) {
        todo!("translate CallExpression at Kotlin line 1973").to_engine_test_module().todo!("translate CallExpression at Kotlin line 2008");
    }
    fn selective_owned_sibling_supplies_required_rss_variable(&self) {
        todo!("translate CallExpression at Kotlin line 2027").to_engine_test_module().todo!("translate CallExpression at Kotlin line 2072");
    }
    fn embedded_materialization_preserves_fragment_argument_variables_across_child_plans(&self) {
        todo!("translate CallExpression at Kotlin line 2080").to_engine_test_module().todo!("translate CallExpression at Kotlin line 2126");
    }
    fn batched_selective_field_resolver_batches_distinct_rematerialization_shapes(&self) {
        let batches = vec![];
        todo!("translate CallExpression at Kotlin line 2150").to_engine_test_module().todo!("translate CallExpression at Kotlin line 2206");
        assert_eq!(vec![vec![todo!("translate BinaryExpression at Kotlin line 2228"), todo!("translate BinaryExpression at Kotlin line 2228")], vec![todo!("translate BinaryExpression at Kotlin line 2229"), todo!("translate BinaryExpression at Kotlin line 2229")]], batches);
    }
    fn null_rematerialization_reports_a_field_error_at_nullable_consumer(&self) {
        todo!("translate CallExpression at Kotlin line 2237").to_engine_test_module().todo!("translate CallExpression at Kotlin line 2277");
    }
    fn null_rematerialization_bubbles_through_non_null_consumer(&self) {
        todo!("translate CallExpression at Kotlin line 2295").to_engine_test_module().todo!("translate CallExpression at Kotlin line 2335");
    }
    fn type_changes_across_root_materializations_report_a_field_error(&self) {
        todo!("translate CallExpression at Kotlin line 2351").to_engine_test_module().todo!("translate CallExpression at Kotlin line 2387");
    }
    fn type_changes_across_nested_object_materializations_report_a_field_error(&self) {
        todo!("translate CallExpression at Kotlin line 2406").to_engine_test_module().todo!("translate CallExpression at Kotlin line 2449");
    }
    fn malformed_nested_object_from_rematerialization_reports_a_field_error(&self) {
        todo!("translate CallExpression at Kotlin line 2472").to_engine_test_module().todo!("translate CallExpression at Kotlin line 2508");
    }
    fn resolver_exceptions_during_rematerialization_report_a_field_error(&self) {
        todo!("translate CallExpression at Kotlin line 2529").to_engine_test_module().todo!("translate CallExpression at Kotlin line 2558");
    }
    fn selective_resolver_rematerializes_data_fetcher_result_list_items(&self) {
        todo!("translate CallExpression at Kotlin line 2577").to_engine_test_module().todo!("translate CallExpression at Kotlin line 2614");
    }
    fn mat_backed_traversal_keeps_the_selective_resolver_result_as_its_source(&self) {
        let instrumentation = RecordingInstrumentation::new();
        let mut selective_source: EngineObjectData;
        todo!("translate CallExpression at Kotlin line 2625").to_engine_test_module().todo!("translate CallExpression at Kotlin line 2638");
        let x_environment = instrumentation.data_fetching_environments.todo!("translate CallExpression at Kotlin line 2647");
        assert_same(selective_source, x_environment.get_source());
    }
    fn selective_field_resolver_materialization_invokes_field_fetching_instrumentation(&self) {
        let instrumentation = RecordingInstrumentation::new();
        todo!("translate CallExpression at Kotlin line 2657").to_engine_test_module().todo!("translate CallExpression at Kotlin line 2688");
        let foo_field_fetching_contexts = instrumentation.field_fetching_contexts.todo!("translate CallExpression at Kotlin line 2698");
        assert_eq!(2, foo_field_fetching_contexts.len());
        todo!("translate CallExpression at Kotlin line 2703");
        todo!("translate CallExpression at Kotlin line 2706");
    }
    fn field_checker_runs_once_for_a_selective_field_read_by_a_child_resolver(&self) {
        let foo_checker_calls = AtomicInteger::new();
        run_selective_field_read_by_child_resolver(foo_checker_calls);
        assert_eq!(1, foo_checker_calls.get());
    }
    fn run_selective_field_read_by_child_resolver(&self, foo_checker_calls: AtomicInteger, foo_resolver_calls: AtomicInteger) {
        todo!("translate CallExpression at Kotlin line 2724").to_engine_test_module().todo!("translate CallExpression at Kotlin line 2761");
    }
    fn field_checker_denial_of_a_selective_field_is_reported(&self) {
        let foo_checker_calls = AtomicInteger::new();
        run_selective_field_denied_by_field_checker(foo_checker_calls);
        assert_eq!(1, foo_checker_calls.get());
    }
    fn run_selective_field_denied_by_field_checker(&self, foo_checker_calls: AtomicInteger, foo_resolver_calls: AtomicInteger) {
        todo!("translate CallExpression at Kotlin line 2780").to_engine_test_module().todo!("translate CallExpression at Kotlin line 2815");
    }
    fn type_checker_reads_multiple_fields_from_selective_source(&self) {
        let foo_checker_calls = AtomicInteger::new();
        let checked_fields = ConcurrentHashMap::new();
        run_type_checker_reading_selective_source(foo_checker_calls, checked_fields);
        assert_eq!(map_of(todo!("translate BinaryExpression at Kotlin line 2837"), todo!("translate BinaryExpression at Kotlin line 2837")), checked_fields);
        assert_eq!(1, foo_checker_calls.get());
    }
    fn run_type_checker_reading_selective_source(&self, foo_checker_calls: AtomicInteger, checked_fields: HashMap<String, i32>, foo_resolver_calls: AtomicInteger) {
        todo!("translate CallExpression at Kotlin line 2846").to_engine_test_module().todo!("translate CallExpression at Kotlin line 2882");
    }
    fn field_checker_reads_its_selective_field(&self) {
        let checked_y = AtomicInteger::new();
        let foo_checker_calls = AtomicInteger::new();
        run_field_checker_reading_selective_field(checked_y, foo_checker_calls);
        assert_eq!(1, checked_y.get());
        assert_eq!(1, foo_checker_calls.get());
    }
    fn run_field_checker_reading_selective_field(&self, checked_y: AtomicInteger, foo_checker_calls: AtomicInteger, foo_resolver_calls: AtomicInteger) {
        todo!("translate CallExpression at Kotlin line 2904").to_engine_test_module().todo!("translate CallExpression at Kotlin line 2940");
    }
    fn materialization_preserves_resolver_selection_directives(&self) {
        todo!("translate CallExpression at Kotlin line 2948").to_engine_test_module().todo!("translate CallExpression at Kotlin line 2980");
    }
    fn resolver_does_not_hydrate_a_selected_field_in_its_output_selection_set(&self) {
        let initial_foo_call = AtomicBoolean::new(true);
        todo!("translate CallExpression at Kotlin line 2990").to_engine_test_module().todo!("translate CallExpression at Kotlin line 3019");
    }
    fn client_and_rss_arguments_remain_isolated_in_output_selection_set(&self) {
        todo!("translate CallExpression at Kotlin line 3027").to_engine_test_module().todo!("translate CallExpression at Kotlin line 3059");
    }
    fn variable_rss_does_not_use_skipped_child_object_plan(&self) {
        todo!("translate CallExpression at Kotlin line 3077").to_engine_test_module().todo!("translate CallExpression at Kotlin line 3146");
    }
    fn embedded_materialization_preserves_ancestor_argument_variables_across_child_plans(&self) {
        todo!("translate CallExpression at Kotlin line 3160").to_engine_test_module().todo!("translate CallExpression at Kotlin line 3201");
    }
    fn type_checker_reads_conditional_field_from_selective_source(&self) {
        todo!("translate CallExpression at Kotlin line 3211").to_engine_test_module().todo!("translate CallExpression at Kotlin line 3269");
    }
}
