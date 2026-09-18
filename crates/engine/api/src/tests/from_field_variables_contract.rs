// Draft only. Source core/engine/api/src/testFixtures/kotlin/viaduct/engine/runtime/execution/FromFieldVariablesContract.kt
use std::collections::{HashMap, HashSet};
use crate::checker_result::CheckerResult;
use crate::checker_result_context::CheckerResultContext;
use crate::engine_execution_context::EngineExecutionContext;
use crate::engine_object_data::EngineObjectData;
use crate::selection_set_variable::FromArgumentVariable;
use crate::selection_set_variable::FromObjectFieldVariable;
use crate::selection_set_variable::FromQueryFieldVariable;
use crate::required_selection_set::RequiredSelectionSet;
use crate::selection_set_variable::SelectionSetVariable;
use crate::variables_resolver::VariableCycleException;
use crate::variables_resolver::VariablesResolver;
use crate::tests::engine_test_module::EngineTestModule;
use crate::tests::mocks::FieldUnbatchedResolverFn;
use crate::tests::mocks::MockFieldUnbatchedResolverExecutor;
use crate::tests::mock_tenant_module_dsl::MockTenantModuleDSL;
use crate::tests::mocks::create_engine_object_data;
use crate::tests::feature_test::fetch_as;
use crate::selections_parser::SelectionsParser;
use crate::checker_executor::CheckerExecutor;
use crate::variable_definitions::VariableFromArgumentDefinitions;
use crate::variable_definitions::VariableFromFieldDefinitions;
use crate::tests::resolver_test_dsl::from_dsl;

// Kotlin line 37
pub trait FromFieldVariablesContract {
    fn field_derived_variable_preserves_directive_sensitive_policy_bypass(&self) {
        let denial = todo!("translate ObjectLiteralExpression at Kotlin line 40");
        let checker = todo!("translate ObjectLiteralExpression at Kotlin line 47");
        EngineTestModule::todo!("translate CallExpression at Kotlin line 55")::todo!("translate CallExpression at Kotlin line 83");
    }
    fn field_derived_variable_does_not_expose_a_value_behind_a_denying_field_checker(&self) {
        assert_denied_value_stays_hidden("codeSource: secret".to_owned(), "[\"codeSource\"]".to_owned(), false);
    }
    fn field_derived_variable_does_not_expose_a_value_below_an_object_behind_a_denying_field_checker(&self) {
        assert_denied_value_stays_hidden("codeSource: vault { code }".to_owned(), "[\"codeSource\", \"code\"]".to_owned(), false);
    }
    fn query_field_derived_variable_does_not_expose_a_value_behind_a_denying_field_checker(&self) {
        assert_denied_value_stays_hidden("codeSource: secret".to_owned(), "[\"codeSource\"]".to_owned(), true);
    }
    fn query_field_derived_variable_does_not_expose_a_value_below_an_object_behind_a_denying_field_checker(&self) {
        assert_denied_value_stays_hidden("codeSource: vault { code }".to_owned(), "[\"codeSource\", \"code\"]".to_owned(), true);
    }
    fn assert_denied_value_stays_hidden(&self, source_selections: String, source_path: String, from_query: bool) {
        let selections = if from_query {
            todo!("translate StringTemplateExpression at Kotlin line 116");
        } else {
            todo!("translate StringTemplateExpression at Kotlin line 118");
        };
        EngineTestModule::from_dsl(todo!("translate StringTemplateExpression at Kotlin line 121").trim_indent())::todo!("translate CallExpression at Kotlin line 130");
    }
    fn field_derived_variables_retain_supported_scalar_values_for_object_and_query_bindings(&self) {
        let date = LocalDate::of(2026, 11, 19);
        let values = vec![todo!("translate BinaryExpression at Kotlin line 140"), todo!("translate BinaryExpression at Kotlin line 141"), todo!("translate BinaryExpression at Kotlin line 142"), todo!("translate BinaryExpression at Kotlin line 143"), todo!("translate BinaryExpression at Kotlin line 144"), todo!("translate BinaryExpression at Kotlin line 145"), todo!("translate BinaryExpression at Kotlin line 146")];
        todo!("translate ForExpression at Kotlin line 148");
    }
    fn field_variables_use_source_response_keys_for_typename_through_named_fragments(&self) {
        todo!("translate NamedFunction at Kotlin line 189");
        todo!("translate CallExpression at Kotlin line 199").todo!("translate CallExpression at Kotlin line 231");
    }
    fn field_variables_resolve_aliases_through_nested_named_fragments(&self) {
        todo!("translate NamedFunction at Kotlin line 239");
        todo!("translate CallExpression at Kotlin line 251").todo!("translate CallExpression at Kotlin line 272");
    }
    fn invalid_variable_name(&self, error: KotlinError) -> String;
    fn is_required_selections_cycle(&self, error: KotlinError) -> bool;
    fn assert_incompatible_variable_error(&self, error: KotlinError, variable_name: String, provider_path: String) {
        assert_eq!(variable_name, invalid_variable_name(error.unwrap()));
    }
    fn assert_required_selections_cycle_error(&self, error: KotlinError) {
        assert!(is_required_selections_cycle(error.unwrap()));
    }
    fn from_object_field_mutation_object_selections_are_rejected(&self) {
        let err = todo!("translate CallExpression at Kotlin line 296");
        assert_mutation_selections_rejected(err, "Mutation".to_owned(), "x".to_owned());
    }
    fn from_query_field_mutation_query_selections_are_rejected(&self) {
        let err = todo!("translate CallExpression at Kotlin line 320");
        assert_mutation_selections_rejected(err, "Mutation".to_owned(), "x".to_owned());
    }
    fn from_object_field_simple(&self) {
        todo!("translate CallExpression at Kotlin line 345").todo!("translate CallExpression at Kotlin line 359");
    }
    fn from_object_field_provider_prerequisite_shares_a_branch_with_variable_use(&self) {
        todo!("translate CallExpression at Kotlin line 366").todo!("translate CallExpression at Kotlin line 395");
    }
    fn from_object_field_shared_branch_waits_for_a_suspended_provider(&self) {
        let consumed = ConcurrentLinkedQueue::new();
        todo!("translate CallExpression at Kotlin line 403").todo!("translate CallExpression at Kotlin line 434");
        assert_eq!(vec![9], consumed.to_list());
    }
    fn from_object_field_shared_branch_under_a_non_root_object_can_be_source_supplied(&self) {
        todo!("translate CallExpression at Kotlin line 442").todo!("translate CallExpression at Kotlin line 465");
    }
    fn from_object_field_shared_branch_variables_resolve_through_parent_demand(&self) {
        let consumed = ConcurrentLinkedQueue::new();
        todo!("translate CallExpression at Kotlin line 473").todo!("translate CallExpression at Kotlin line 513");
        assert_eq!(map_of(todo!("translate BinaryExpression at Kotlin line 517"), todo!("translate BinaryExpression at Kotlin line 517")), consumed.todo!("translate CallExpression at Kotlin line 517").each_count());
    }
    fn from_object_field_shared_branches_can_consume_each_other_s_independent_providers(&self) {
        let consumed = ConcurrentLinkedQueue::new();
        todo!("translate CallExpression at Kotlin line 523").todo!("translate CallExpression at Kotlin line 557");
        assert_eq!(map_of(todo!("translate BinaryExpression at Kotlin line 560"), todo!("translate BinaryExpression at Kotlin line 560")), consumed.todo!("translate CallExpression at Kotlin line 560").each_count());
    }
    fn from_object_field_shared_branch_keeps_argument_distinct_provider_and_consumer_objects_separate(&self) {
        todo!("translate CallExpression at Kotlin line 565").todo!("translate CallExpression at Kotlin line 587");
    }
    fn from_object_field_variable_on_the_shared_branch_field_waits_for_its_provider(&self) {
        let requested_ids = ConcurrentLinkedQueue::new();
        todo!("translate CallExpression at Kotlin line 595").todo!("translate CallExpression at Kotlin line 616");
        assert_eq!(map_of(todo!("translate BinaryExpression at Kotlin line 619"), todo!("translate BinaryExpression at Kotlin line 619")), requested_ids.todo!("translate CallExpression at Kotlin line 619").each_count());
    }
    fn from_object_field_variable_on_the_shared_branch_field_can_match_the_provider_s_argument_values(&self) {
        let requested_ids = ConcurrentLinkedQueue::new();
        todo!("translate CallExpression at Kotlin line 625").todo!("translate CallExpression at Kotlin line 646");
        assert_eq!(set_of(1), requested_ids.to_set());
    }
    fn from_object_field_variable_on_the_shared_branch_field_is_bound_per_list_occurrence(&self) {
        let requested = ConcurrentLinkedQueue::new();
        todo!("translate CallExpression at Kotlin line 655").todo!("translate CallExpression at Kotlin line 686");
        assert_eq!(map_of(todo!("translate BinaryExpression at Kotlin line 691"), todo!("translate BinaryExpression at Kotlin line 691"), todo!("translate BinaryExpression at Kotlin line 691"), todo!("translate BinaryExpression at Kotlin line 691")), requested.todo!("translate CallExpression at Kotlin line 692").each_count());
    }
    fn from_object_field_variable_on_the_shared_branch_field_accepts_a_null_provider_value(&self) {
        todo!("translate CallExpression at Kotlin line 698").todo!("translate CallExpression at Kotlin line 717");
    }
    fn from_object_field_variable_on_the_shared_branch_field_reports_a_failed_provider_instead_of_hanging(&self) {
        let requested_ids = ConcurrentLinkedQueue::new();
        todo!("translate CallExpression at Kotlin line 725").todo!("translate CallExpression at Kotlin line 746");
        assert_eq!(vec![1], requested_ids.to_list(), "Only the provider may run when its value fails".to_owned());
    }
    fn from_object_field_variable_on_the_shared_branch_field_resolves_through_parent_demand(&self) {
        todo!("translate CallExpression at Kotlin line 756").todo!("translate CallExpression at Kotlin line 795");
    }
    fn from_object_field_variable_on_the_shared_branch_field_resolves_inside_a_nested_input_value(&self) {
        let requested_ids = ConcurrentLinkedQueue::new();
        todo!("translate CallExpression at Kotlin line 804").todo!("translate CallExpression at Kotlin line 826");
        assert_eq!(map_of(todo!("translate BinaryExpression at Kotlin line 829"), todo!("translate BinaryExpression at Kotlin line 829")), requested_ids.todo!("translate CallExpression at Kotlin line 829").each_count());
    }
    fn from_object_field_shared_branch_field_variable_and_a_variable_on_its_leaf_resolve_together(&self) {
        todo!("translate CallExpression at Kotlin line 834").todo!("translate CallExpression at Kotlin line 860");
    }
    fn from_object_field_statically_excluded_variable_use_on_the_shared_branch_field_does_not_execute(&self) {
        todo!("translate ForExpression at Kotlin line 867");
    }
    fn from_object_field_shared_branch_resolves_chained_providers_through_nested_input_values(&self) {
        let consumed = ConcurrentLinkedQueue::new();
        todo!("translate CallExpression at Kotlin line 899").todo!("translate CallExpression at Kotlin line 934");
        assert_eq!(vec![vec![1, 9], vec![2, 10]], consumed.to_list());
    }
    fn from_object_field_shared_branch_does_not_invoke_statically_excluded_consumers(&self) {
        todo!("translate ForExpression at Kotlin line 942");
    }
    fn from_object_field_variables_used_by_field_on_non_root_object(&self) {
        todo!("translate CallExpression at Kotlin line 977").todo!("translate CallExpression at Kotlin line 1003");
    }
    fn from_object_field_selection_is_field_with_omitted_arg_and_default_value(&self) {
        todo!("translate CallExpression at Kotlin line 1010").todo!("translate CallExpression at Kotlin line 1028");
    }
    fn from_object_field_selection_is_field_with_arg(&self) {
        todo!("translate CallExpression at Kotlin line 1035").todo!("translate CallExpression at Kotlin line 1053");
    }
    fn from_object_field_selection_is_field_with_omitted_argument_value(&self) {
        todo!("translate CallExpression at Kotlin line 1060").todo!("translate CallExpression at Kotlin line 1078");
    }
    fn from_object_field_selection_is_aliased(&self) {
        todo!("translate CallExpression at Kotlin line 1085").todo!("translate CallExpression at Kotlin line 1099");
    }
    fn from_object_field_selection_is_list_valued(&self) {
        todo!("translate CallExpression at Kotlin line 1106").todo!("translate CallExpression at Kotlin line 1122");
    }
    fn from_object_field_single_field_multiple_variable_multiple_variables_on_required_selection(&self) {
        todo!("translate CallExpression at Kotlin line 1129").todo!("translate CallExpression at Kotlin line 1149");
    }
    fn from_object_field_single_field_multiple_variable_multiple_required_selections_with_variables(&self) {
        todo!("translate CallExpression at Kotlin line 1156").todo!("translate CallExpression at Kotlin line 1178");
    }
    fn from_object_field_selection_traverses_through_object(&self) {
        todo!("translate CallExpression at Kotlin line 1185").todo!("translate CallExpression at Kotlin line 1210");
    }
    fn from_object_field_selection_traverses_through_null_object(&self) {
        todo!("translate CallExpression at Kotlin line 1217").todo!("translate CallExpression at Kotlin line 1236");
    }
    fn from_object_field_selection_traverses_through_union(&self) {
        let err = todo!("translate CallExpression at Kotlin line 1243").unwrap();
        assert_eq!("x".to_owned(), invalid_variable_name(err));
    }
    fn invalid_from_object_field_selection_output_type_is_not_compatible_with_variable_input_type_nullability_mismatch(&self) {
        let err = todo!("translate CallExpression at Kotlin line 1278");
        assert_incompatible_variable_error(err, "b".to_owned(), "z".to_owned());
    }
    fn invalid_from_object_field_selection_output_type_is_not_compatible_with_variable_input_type_type_mismatch(&self) {
        let err = todo!("translate CallExpression at Kotlin line 1295");
        assert_incompatible_variable_error(err, "b".to_owned(), "z".to_owned());
    }
    fn from_object_field_same_variable_name_used_in_operation_variable_and_annotation_variable(&self) {
        todo!("translate CallExpression at Kotlin line 1312").todo!("translate CallExpression at Kotlin line 1326");
    }
    fn from_object_field_same_variable_name_used_in_multiple_selection_sets(&self) {
        todo!("translate CallExpression at Kotlin line 1336").todo!("translate CallExpression at Kotlin line 1352");
    }
    fn invalid_from_object_field_variable_used_in_conditional_directive(&self) {
        let err = todo!("translate CallExpression at Kotlin line 1359").unwrap();
        assert_eq!("z".to_owned(), invalid_variable_name(err));
    }
    fn invalid_from_object_field_variable_depends_on_a_field_in_its_own_subselections(&self) {
        let err = todo!("translate CallExpression at Kotlin line 1376").unwrap();
        assert!(todo!("translate IsExpression at Kotlin line 1391"));
    }
    fn invalid_from_object_field_variable_selects_a_field_that_uses_it(&self) {
        let err = todo!("translate CallExpression at Kotlin line 1396").unwrap();
        assert!(todo!("translate IsExpression at Kotlin line 1406"));
    }
    fn invalid_from_object_field_deadlock_between_2_variables_same_selection_set(&self) {
        let err = todo!("translate CallExpression at Kotlin line 1411").unwrap();
        assert!(todo!("translate IsExpression at Kotlin line 1429"));
    }
    fn invalid_from_object_field_deadlock_between_2_variables_diff_selection_sets(&self) {
        let err = todo!("translate CallExpression at Kotlin line 1434");
        assert_required_selections_cycle_error(err);
    }
    fn invalid_from_query_field_path_refers_to_missing_selection(&self) {
        let err = todo!("translate CallExpression at Kotlin line 1454").unwrap_as();
        assert!(check_not_null(err.message).contains("No selections found for path".to_owned()), err.message.or_empty());
    }
    fn invalid_from_query_field_path_ends_on_object(&self) {
        let err = todo!("translate CallExpression at Kotlin line 1470").unwrap();
        assert_eq!("b".to_owned(), invalid_variable_name(err));
    }
    fn from_query_field_simple(&self) {
        todo!("translate CallExpression at Kotlin line 1495").todo!("translate CallExpression at Kotlin line 1509");
    }
    fn from_query_field_variables_used_by_field_on_non_root_object(&self) {
        todo!("translate CallExpression at Kotlin line 1516").todo!("translate CallExpression at Kotlin line 1542");
    }
    fn from_query_field_binds_variable_to_query_field_with_different_name(&self) {
        todo!("translate CallExpression at Kotlin line 1549").todo!("translate CallExpression at Kotlin line 1563");
    }
    fn from_query_field_returns_null_value(&self) {
        todo!("translate CallExpression at Kotlin line 1570").todo!("translate CallExpression at Kotlin line 1585");
    }
    fn from_query_field_single_field_multiple_variable_multiple_variables_on_required_selection(&self) {
        todo!("translate CallExpression at Kotlin line 1592").todo!("translate CallExpression at Kotlin line 1612");
    }
    fn invalid_from_query_field_variable_name_overlaps_with_object_field_variable(&self) {
        let err = todo!("translate CallExpression at Kotlin line 1619").unwrap();
        let msg = check_not_null(err.message);
        assert!(msg.contains("name".to_owned()), msg);
        assert!(msg.contains("unused variables".to_owned()) || msg.contains("duplicate bindings".to_owned()), msg);
    }
    fn invalid_from_query_field_variable_name_overlaps_with_argument_variable(&self) {
        let err = todo!("translate CallExpression at Kotlin line 1644").unwrap();
        let msg = check_not_null(err.message);
        assert!(msg.contains("name".to_owned()), msg);
        assert!(msg.contains("unused variables".to_owned()) || msg.contains("duplicate bindings".to_owned()), msg);
    }
    fn mixed_variables_from_query_field_and_from_argument(&self) {
        todo!("translate CallExpression at Kotlin line 1668").todo!("translate CallExpression at Kotlin line 1688");
    }
    fn argument_and_field_variables_nested_in_json_literals_are_bound(&self) {
        todo!("translate CallExpression at Kotlin line 1695").todo!("translate CallExpression at Kotlin line 1710");
    }
    fn from_object_field_a_failed_source_nested_in_a_json_literal_surfaces_as_an_error(&self) {
        let echoed = ConcurrentLinkedQueue::new();
        todo!("translate CallExpression at Kotlin line 1719").todo!("translate CallExpression at Kotlin line 1727");
        assert!(echoed.is_empty(), "The consumer must not run with a failed source".to_owned());
    }
    fn mixed_variables_from_query_field_and_from_object_field(&self) {
        todo!("translate CallExpression at Kotlin line 1737").todo!("translate CallExpression at Kotlin line 1761");
    }
    fn from_arg_simple(&self) {
        todo!("translate CallExpression at Kotlin line 1768").todo!("translate CallExpression at Kotlin line 1777");
    }
    fn from_arg_omitted_nullable_argument_binds_null(&self) {
        todo!("translate CallExpression at Kotlin line 1784").todo!("translate CallExpression at Kotlin line 1793");
    }
    fn from_arg_nullable_list_argument_binds_where_the_same_list_type_is_expected(&self) {
        EngineTestModule::from_dsl(todo!("translate StringTemplateExpression at Kotlin line 1802").trim_indent())::todo!("translate CallExpression at Kotlin line 1812");
    }
    fn invalid_from_arg_nullable_list_argument_where_a_non_null_list_is_expected(&self) {
        let err = todo!("translate CallExpression at Kotlin line 1820");
        assert_eq!("flags".to_owned(), invalid_variable_name(err.unwrap()));
    }
    fn from_arg_binds_argument_to_variable_with_a_different_name(&self) {
        todo!("translate CallExpression at Kotlin line 1840").todo!("translate CallExpression at Kotlin line 1849");
    }
    fn from_arg_path_traverses_nested_input(&self) {
        todo!("translate CallExpression at Kotlin line 1856").todo!("translate CallExpression at Kotlin line 1870");
    }
    fn from_arg_path_traverses_through_null_object(&self) {
        todo!("translate CallExpression at Kotlin line 1877").todo!("translate CallExpression at Kotlin line 1891");
    }
    fn from_arg_arg_has_default_value(&self) {
        todo!("translate CallExpression at Kotlin line 1899").todo!("translate CallExpression at Kotlin line 1908");
    }
    fn from_arg_arg_from_operation_variable(&self) {
        todo!("translate CallExpression at Kotlin line 1916").todo!("translate CallExpression at Kotlin line 1925");
    }
    fn from_arg_same_variable_name_used_in_same_argument_with_different_values(&self) {
        todo!("translate CallExpression at Kotlin line 1932").todo!("translate CallExpression at Kotlin line 1946");
    }
    fn from_arg_uses_an_arg_variable_with_the_same_name_as_an_unbound_argument(&self) {
        todo!("translate CallExpression at Kotlin line 1953").todo!("translate CallExpression at Kotlin line 1966");
    }
    fn mixed_variables_non_root_resolver_uses_from_object_field_in_query_fragment(&self) {
        todo!("translate CallExpression at Kotlin line 1973").todo!("translate CallExpression at Kotlin line 2000");
    }
}

// Kotlin line 2006
pub fn field_with_from_field_variables(receiver: MockTenantModuleDSL<()>, coord: (String, String), object_selections_text: Option<String>, query_selections_text: Option<String>, variables: Vec<SelectionSetVariable>, resolve_fn: FieldUnbatchedResolverFn) {
    let object_selections = todo!("translate SafeQualifiedExpression at Kotlin line 2013");
    let query_selections = todo!("translate SafeQualifiedExpression at Kotlin line 2014");
    let variables_resolvers = VariablesResolver::from_selection_set_variables(object_selections, query_selections, variables, false);
    todo!("translate CallExpression at Kotlin line 2022");
}

// Kotlin line 2047
fn unwrap(receiver: KotlinError) -> KotlinError { todo!("translate SafeQualifiedExpression at Kotlin line 2048").unwrap_or_else(|| self) }

// Kotlin line 2050
fn unwrap_as<T>(receiver: KotlinError) -> T { todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 2051").unwrap_or_else(|| todo!("map exception to Result at Kotlin line 2052")) }
