// Draft only. Source core/engine/api/src/testFixtures/kotlin/viaduct/engine/runtime/execution/RequiredSelectionsContract.kt
use std::collections::{HashMap, HashSet};
use vd_engine_wiring::engine_configuration::EngineConfiguration;
use crate::engine_object_data::EngineObjectData;
use crate::engine_schema::EngineSchema;
use crate::tests::engine_test_module::EngineTestModule;
use crate::tests::mocks::MockFieldUnbatchedResolverExecutor;
use crate::tests::mocks::MockVariablesResolver;
use crate::tests::mocks::create_engine_object_data;
use crate::tests::mocks::create_rss;
use crate::tests::feature_test::feature_test_default;
use crate::tests::feature_test::fetch_as;
use crate::tests::resolver_test_dsl::from_dsl;
use vd_shared_graphql::scoped_schema_builder::SchemaScopingMode;
use vd_shared_graphql::scoped_schema_builder::SchemaView;
use vd_shared_graphql::scoped_schema_builder::ScopedSchemaBuilder;

// Kotlin line 32
pub trait RequiredSelectionsContract {
    fn execute_sibling_selection(&self) -> ExecutionResult {
        let module = todo!("translate CallExpression at Kotlin line 35");
        return execute_query(module, "{foo}".to_owned());
    }
    fn execute_transitive_selection(&self) -> ExecutionResult {
        let module = todo!("translate CallExpression at Kotlin line 48");
        return execute_query(module, "{foo}".to_owned());
    }
    fn execute_aliased_selection(&self) -> ExecutionResult {
        let module = todo!("translate CallExpression at Kotlin line 67");
        return execute_query(module, "{foo}".to_owned());
    }
    fn resolver_reads_required_sibling_field(&self) {
        let result = execute_sibling_selection();
        assert_eq!(map_of(todo!("translate BinaryExpression at Kotlin line 82")), result.to_specification()["data".to_owned()]);
        assert!(result.errors.is_empty());
    }
    fn resolver_reads_transitive_required_selection(&self) {
        let result = execute_transitive_selection();
        assert_eq!(map_of(todo!("translate BinaryExpression at Kotlin line 89")), result.to_specification()["data".to_owned()]);
        assert!(result.errors.is_empty());
    }
    fn resolver_reads_aliased_required_selection(&self) {
        let result = execute_aliased_selection();
        assert_eq!(map_of(todo!("translate BinaryExpression at Kotlin line 96")), result.to_specification()["data".to_owned()]);
        assert!(result.errors.is_empty());
    }
    fn required_selections_use_deep_aliases(&self) {
        todo!("translate CallExpression at Kotlin line 102");
    }
    fn required_selections_use_arguments(&self) {
        todo!("translate CallExpression at Kotlin line 128");
    }
    fn required_selections_use_aliases_and_arguments(&self) {
        todo!("translate CallExpression at Kotlin line 150");
    }
    fn required_selections_select_an_argumented_field_multiple_times(&self) {
        todo!("translate CallExpression at Kotlin line 172");
    }
    fn required_selections_use_fragments(&self) {
        todo!("translate CallExpression at Kotlin line 196");
    }
    fn required_fragments_accept_repeatable_metadata_on_definitions(&self) {
        todo!("translate NamedFunction at Kotlin line 214");
        todo!("translate CallExpression at Kotlin line 224").todo!("translate CallExpression at Kotlin line 238");
    }
    fn child_rss_keeps_pruned_fragments_separate_from_operation_fragments(&self) {
        let module = todo!("translate CallExpression at Kotlin line 245");
// REVIEW excluded engine selector:         let flag_managers = vec![MockFlagManager::disabled, MockFlagManager::create(FlagManager::flags::enable_mat_resolution)];
        todo!("translate ForExpression at Kotlin line 300");
    }
    fn required_selections_use_untyped_inline_fragments(&self) {
        todo!("translate CallExpression at Kotlin line 317");
    }
    fn required_selections_use_typed_inline_fragments(&self) {
        todo!("translate CallExpression at Kotlin line 335");
    }
    fn resolve_fields_with_shared_requirement(&self) {
        let baz_count = AtomicInteger::new();
        todo!("translate CallExpression at Kotlin line 354");
    }
    fn selective_field_executes_once_for_a_single_selection_shape(&self) {
        let details_count = AtomicInteger::new();
        let details_selections = ConcurrentHashMap::new_key_set();
        todo!("translate CallExpression at Kotlin line 386");
        assert_eq!(1, details_count.get());
        assert_eq!(set_of("a".to_owned()), details_selections);
    }
    fn selective_field_executes_separately_for_client_and_resolver_rss_shapes(&self) {
        let details_count = AtomicInteger::new();
        let details_selections = ConcurrentHashMap::new_key_set();
        todo!("translate CallExpression at Kotlin line 432");
        assert_eq!(2, details_count.get());
        assert_eq!(set_of("a".to_owned(), "b".to_owned()), details_selections);
    }
    fn selective_required_selection_and_client_query_selection_both_reach_the_selective_resolver(&self) -> Inferred { run_selective_required_selection_with_client_selection() }
    fn run_selective_required_selection_with_client_selection(&self, details_count: AtomicInteger, details_selections: HashSet<String>) {
        todo!("translate CallExpression at Kotlin line 488");
    }
    fn parent_field_accesses_already_requested_parent_fields_through_named_fragment(&self) {
        todo!("translate CallExpression at Kotlin line 544");
    }
    fn nested_parent_field_accesses_already_requested_grandparent_fields(&self) {
        todo!("translate CallExpression at Kotlin line 600");
    }
    fn parent_field_with_resolver_argument_variables_runs_child_plan(&self) {
        let resolved_name_locales = ConcurrentHashMap::new_key_set();
        todo!("translate CallExpression at Kotlin line 654");
        assert_eq!(set_of("en".to_owned()), resolved_name_locales);
    }
    fn parent_field_with_child_object_field_variables_runs_child_plan(&self) {
        let resolved_name_locales = ConcurrentHashMap::new_key_set();
        todo!("translate CallExpression at Kotlin line 721");
        assert_eq!(set_of("de".to_owned()), resolved_name_locales);
    }
    fn checker_selecting_a_parent_field_fails_bootstrap(&self) {
        let exception = todo!("translate CallExpression at Kotlin line 789");
        assert!(todo!("translate CallExpression at Kotlin line 810").todo!("translate CallExpression at Kotlin line 810"), exception.to_string());
    }
    fn checker_selects_a_field_whose_resolver_reads_a_parent_field(&self) {
        let checked_company_names = ConcurrentHashMap::new_key_set();
        todo!("translate CallExpression at Kotlin line 821");
        assert_eq!(set_of("Airbnb".to_owned()), checked_company_names);
    }
    fn parent_field_in_variable_resolver_required_selection_is_available_to_variables_resolver(&self) {
        let resolved_name_locales = ConcurrentHashMap::new_key_set();
        let variable_locales = ConcurrentHashMap::new_key_set();
        todo!("translate CallExpression at Kotlin line 872");
        assert_eq!(set_of("fr".to_owned()), variable_locales);
        assert_eq!(set_of("fr".to_owned()), resolved_name_locales);
    }
    fn parent_field_selections_honor_conditional_directives(&self) {
        let company_name_count = AtomicInteger::new();
        todo!("translate CallExpression at Kotlin line 938");
        assert_eq!(1, company_name_count.get());
    }
    fn plain_oer_keys_cause_required_selections_to_reuse_client_selection_shape(&self) {
        let details_count = AtomicInteger::new();
        let details_selections = ConcurrentHashMap::new_key_set();
        let engine_config = EngineConfiguration::feature_test_default::copy(MockFlagManager::disabled);
        todo!("translate CallExpression at Kotlin line 1009");
        assert_eq!(1, details_count.get());
        assert_eq!(set_of("a".to_owned()), details_selections);
    }
    fn non_selective_required_selection_is_shared_across_client_query_and_dependency_selections(&self) {
        let details_count = AtomicInteger::new();
        run_non_selective_required_selection_with_client_selection(details_count);
        assert_eq!(1, details_count.get());
    }
    fn run_non_selective_required_selection_with_client_selection(&self, details_count: AtomicInteger, details_selections: HashSet<String>) {
        todo!("translate CallExpression at Kotlin line 1091");
    }
    fn resolver_rss_variants_both_read_a_selective_required_selection(&self) -> Inferred { run_selective_required_selection_across_rss_variants() }
    fn run_selective_required_selection_across_rss_variants(&self, details_count: AtomicInteger, details_selections: HashSet<String>) {
        todo!("translate CallExpression at Kotlin line 1148");
    }
    fn object_rss_node_selection_ignores_nested_fragment_on_other_implementation(&self) {
        todo!("translate CallExpression at Kotlin line 1219");
    }
    fn required_selection_with_impossible_sibling_implementation_dependency_can_be_resolved(&self) {
        todo!("translate CallExpression at Kotlin line 1304");
    }
    fn sibling_cyclic_required_selections_keep_direct_materializations_during_execution(&self) {
        let b_in_a_plan_child_plan_count = AtomicInteger::new(-1);
        todo!("translate CallExpression at Kotlin line 1408");
        assert_eq!(1, b_in_a_plan_child_plan_count.get());
    }
    fn selective_query_field_supplies_resolver_and_checker_required_selections(&self) {
        let checker_count = AtomicInteger::new();
        run_selective_query_field_with_resolver_and_checker_selections(checker_count);
        assert_eq!(1, checker_count.get());
    }
    fn run_selective_query_field_with_resolver_and_checker_selections(&self, details_count: AtomicInteger, details_selections: HashSet<String>, checker_count: AtomicInteger) {
        todo!("translate CallExpression at Kotlin line 1465");
    }
    fn selective_required_selection_supplies_resolver_and_type_checker_required_selections(&self) {
        let checker_count = AtomicInteger::new();
        run_selective_required_selection_with_resolver_and_type_checker_selections(checker_count);
        assert_eq!(1, checker_count.get());
    }
    fn run_selective_required_selection_with_resolver_and_type_checker_selections(&self, details_count: AtomicInteger, details_selections: HashSet<String>, checker_count: AtomicInteger) {
        todo!("translate CallExpression at Kotlin line 1545");
    }
    fn selective_required_selection_through_interface_inline_fragment_uses_concrete_runtime_type(&self) {
        let details_count = AtomicInteger::new();
        todo!("translate CallExpression at Kotlin line 1614");
        assert_eq!(1, details_count.get());
    }
    fn descendant_fields_of_a_selective_resolver_are_not_keyed_selectively(&self) {
        todo!("translate CallExpression at Kotlin line 1677");
    }
    fn resolve_field_with_multiple_requirements(&self) {
        todo!("translate CallExpression at Kotlin line 1729");
    }
    fn resolve_fields_multiple_mergeable_requirements(&self) -> Inferred { run_multiple_mergeable_requirements() }
    fn run_multiple_mergeable_requirements(&self, bar_count: AtomicInteger) {
        todo!("translate CallExpression at Kotlin line 1752");
    }
    fn proxy_engine_object_data_reads_required_selections_through_two_nested_client_and_rss_merges(&self) {
        let outer_count = AtomicInteger::new();
        let middle_count = AtomicInteger::new();
        run_required_selections_through_nested_merges(outer_count, middle_count);
        assert_eq!(1, outer_count.get());
        assert_eq!(1, middle_count.get());
    }
    fn run_required_selections_through_nested_merges(&self, outer_count: AtomicInteger, middle_count: AtomicInteger, inner_count: AtomicInteger, inner_selections: HashSet<String>) {
        todo!("translate CallExpression at Kotlin line 1818");
    }
    fn variable_resolver_rss_reads_through_multiple_selective_fields_including_abstract_hop(&self) {
        let middle_count = AtomicInteger::new();
        let node_count = AtomicInteger::new();
        todo!("translate CallExpression at Kotlin line 1905");
        assert_eq!(1, middle_count.get());
        assert_eq!(2, node_count.get());
    }
    fn two_resolvers_with_structurally_equivalent_variable_resolver_rs_ses_both_resolve_correctly(&self) {
        let shared_nested_rss = create_rss("Query".to_owned(), "z".to_owned());
        let shared_variables_resolver = todo!("translate CallExpression at Kotlin line 2031");
        let shared_resolvers = vec![shared_variables_resolver];
        todo!("translate CallExpression at Kotlin line 2037");
    }
    fn resolve_private_field_in_rss(&self) {
        let full_schema_sdl = todo!("translate StringTemplateExpression at Kotlin line 2075");
        let bootstrapper = todo!("translate CallExpression at Kotlin line 2081");
        let private_schema = EngineSchema::new(ScopedSchemaBuilder::new(bootstrapper.full_schema.schema, vec![], SchemaScopingMode::ScopeAware::new(set_of("scoped".to_owned(), "private".to_owned())))::build(SchemaView::Scoped::new(set_of("scoped".to_owned())))::filtered);
        todo!("translate CallExpression at Kotlin line 2099");
    }
    fn resolve_field_with_query_value_fragment_simple_field_access(&self) {
        todo!("translate CallExpression at Kotlin line 2107");
    }
    fn object_selections_conditional_directives_honor_per_item_variables(&self) {
        let selected_value_count = AtomicInteger::new();
        todo!("translate CallExpression at Kotlin line 2130");
        assert_eq!(1, selected_value_count.get());
    }
    fn resolver_reads_conditionally_excluded_required_selections_as_null(&self) {
        todo!("translate CallExpression at Kotlin line 2197");
    }
    fn resolver_reads_statically_excluded_and_partially_excluded_required_selections(&self) {
        todo!("translate CallExpression at Kotlin line 2228");
    }
    fn resolver_reads_an_object_whose_required_selections_are_all_conditionally_excluded_as_null(&self) {
        todo!("translate CallExpression at Kotlin line 2258");
    }
    fn resolver_reads_conditionally_excluded_required_selections_of_list_elements_and_deeper_objects_as_null(&self) {
        todo!("translate CallExpression at Kotlin line 2294");
    }
    fn resolve_field_with_query_value_fragment_with_aliases(&self) {
        todo!("translate CallExpression at Kotlin line 2333");
    }
    fn resolve_field_with_query_value_fragment_with_arguments(&self) {
        todo!("translate CallExpression at Kotlin line 2356");
    }
    fn resolve_field_with_query_value_fragment_using_fragments(&self) {
        todo!("translate CallExpression at Kotlin line 2384");
    }
    fn resolve_field_with_query_value_fragment_and_object_value_fragment_together(&self) {
        todo!("translate CallExpression at Kotlin line 2407");
    }
    fn resolve_field_with_query_value_fragment_transitive_dependencies(&self) {
        todo!("translate CallExpression at Kotlin line 2431");
    }
    fn resolve_field_with_query_value_fragment_multiple_query_selections(&self) {
        let user_count = AtomicInteger::new();
        let config_count = AtomicInteger::new();
        todo!("translate CallExpression at Kotlin line 2461");
    }
    fn resolve_field_with_query_value_fragment_inline_fragment_without_type_condition(&self) {
        todo!("translate CallExpression at Kotlin line 2502");
    }
    fn resolve_field_with_query_value_fragment_handles_null_gracefully(&self) {
        todo!("translate CallExpression at Kotlin line 2525");
    }
    fn mutation_with_query_value_fragment_is_rejected(&self) {
        let err = todo!("translate CallExpression at Kotlin line 2546");
        assert_mutation_selections_rejected(err, "Mutation".to_owned(), "string1".to_owned());
    }
    fn resolve_mutation_with_explicit_query(&self) {
        todo!("translate CallExpression at Kotlin line 2567");
    }
    fn resolve_field_with_query_value_fragment_nested_object_access(&self) {
        todo!("translate CallExpression at Kotlin line 2588");
    }
    fn resolve_field_with_query_value_fragment_typed_inline_fragment(&self) {
        todo!("translate CallExpression at Kotlin line 2612");
    }
    fn query_value_fragment_with_unclosed_brace_should_fail_at_build_time(&self) {
        todo!("translate CallExpression at Kotlin line 2635");
    }
    fn query_value_fragment_with_invalid_field_syntax_should_fail_at_build_time(&self) {
        todo!("translate CallExpression at Kotlin line 2652");
    }
    fn query_value_fragment_referencing_non_existent_field_should_fail_at_build_time(&self) {
        let err = todo!("translate CallExpression at Kotlin line 2667");
        assert!(err.message.or_empty().contains("Field 'nonExistentField' in type 'Query' is undefined".to_owned()), err.message.or_empty());
    }
    fn query_value_fragment_with_invalid_fragment_syntax_should_fail_at_build_time(&self) {
        todo!("translate CallExpression at Kotlin line 2688");
    }
    fn query_value_fragment_with_invalid_variable_syntax_should_fail_at_build_time(&self) {
        todo!("translate CallExpression at Kotlin line 2703");
    }
    fn query_value_fragment_with_empty_selection_set_should_fail_at_build_time(&self) {
        todo!("translate CallExpression at Kotlin line 2718");
    }
    fn query_value_fragment_with_wrong_type_condition_should_fail_at_build_time(&self) {
        let err = todo!("translate CallExpression at Kotlin line 2734");
        assert!(err.message.or_empty().contains("Other".to_owned()), err.message.or_empty());
    }
    fn query_rss_variable_resolver_is_planned_when_repeated_fragment_spread_has_runtime_directive(&self) {
        todo!("translate CallExpression at Kotlin line 2761");
    }
    fn field_level_checker_rss_rooted_on_query_does_not_leak_into_sibling_interface_implementor(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 2802").trim_indent();
        let checker_invocations = ConcurrentHashMap::new();
        todo!("translate CallExpression at Kotlin line 2811");
    }
    fn plan_for_test(&self, child_plan: FieldChildPlan) -> QueryPlan { todo!("translate CallExpression at Kotlin line 2854") }
}

// Kotlin line 2859
pub fn assert_mutation_selections_rejected(error: KotlinError, type_name: String, field_name: String) {
    let expected = format!("Mutation resolver {}.{} must not declare object or query selections", type_name, field_name);
    let messages = todo!("translate CallExpression at Kotlin line 2866").todo!("translate CallExpression at Kotlin line 2866").to_list();
    assert!(messages.todo!("translate CallExpression at Kotlin line 2867"), messages.join_to_string("\ncaused by: ".to_owned()));
}
