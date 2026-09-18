// Draft only. Source core/engine/api/src/testFixtures/kotlin/viaduct/engine/runtime/execution/SubqueryExecutionContract.kt
use std::collections::{HashMap, HashSet};
use vd_engine_wiring::engine_configuration::EngineConfiguration;
use crate::engine_object_data::EngineObjectData;
use crate::tests::engine_test_module::EngineTestModule;
use crate::tests::mocks::MockFieldUnbatchedResolverExecutor;
use crate::tests::mocks::create_engine_object_data;
use crate::tests::feature_test::feature_test_default;
use crate::tests::feature_test::fetch_as;

// Kotlin line 26
pub trait SubqueryExecutionContract {
// REVIEW excluded engine selector:     fn flag_manager(&self) -> FlagManager;
    fn run_subquery_test(&self, without_default_query_node_resolvers: bool, block: Inferred) {
// REVIEW excluded engine selector:         run_contract_test(without_default_query_node_resolvers, EngineConfiguration::feature_test_default::copy(self.flag_manager), block);
    }
    fn ctx_query_executes_subquery_against_query_root(&self) {
        todo!("translate CallExpression at Kotlin line 66").todo!("translate CallExpression at Kotlin line 109");
    }
    fn ctx_query_accepts_resolver_selection_set(&self) {
        todo!("translate CallExpression at Kotlin line 117").todo!("translate CallExpression at Kotlin line 160");
    }
    fn ctx_query_accesses_multiple_query_fields(&self) {
        todo!("translate CallExpression at Kotlin line 168").todo!("translate CallExpression at Kotlin line 212");
    }
    fn ctx_query_with_field_arguments(&self) {
        todo!("translate CallExpression at Kotlin line 220").todo!("translate CallExpression at Kotlin line 268");
    }
    fn ctx_query_with_graph_ql_variables(&self) {
        todo!("translate CallExpression at Kotlin line 276").todo!("translate CallExpression at Kotlin line 323");
    }
    fn ctx_mutation_with_graph_ql_variables(&self) {
        todo!("translate CallExpression at Kotlin line 331").todo!("translate CallExpression at Kotlin line 385");
    }
    fn ctx_mutation_executes_subquery_against_mutation_root(&self) {
        todo!("translate CallExpression at Kotlin line 396").todo!("translate CallExpression at Kotlin line 447");
    }
    fn query_resolver_can_execute_mutation_subquery_at_engine_level(&self) {
        todo!("translate CallExpression at Kotlin line 465").todo!("translate CallExpression at Kotlin line 502");
    }
    fn query_selections_provides_alternative_to_ctx_query_for_simple_cases(&self) {
        todo!("translate CallExpression at Kotlin line 518").todo!("translate CallExpression at Kotlin line 569");
    }
    fn nested_subquery_execution(&self) {
        todo!("translate CallExpression at Kotlin line 578").todo!("translate CallExpression at Kotlin line 633");
    }
    fn nested_subqueries_with_different_variables_are_isolated(&self) {
        todo!("translate CallExpression at Kotlin line 641").todo!("translate CallExpression at Kotlin line 702");
    }
    fn subquery_variables_do_not_leak_to_parent_query(&self) {
        todo!("translate CallExpression at Kotlin line 710").todo!("translate CallExpression at Kotlin line 755");
    }
    fn ctx_query_with_fragment_spreads_and_variables(&self) {
        todo!("translate CallExpression at Kotlin line 763").todo!("translate CallExpression at Kotlin line 859");
    }
    fn ctx_mutation_returns_error_when_schema_has_no_mutation_type(&self) {
        todo!("translate CallExpression at Kotlin line 882").todo!("translate CallExpression at Kotlin line 924");
    }
    fn ctx_query_returns_error_with_field_resolution_failed_when_resolver_throws(&self) {
        todo!("translate CallExpression at Kotlin line 939").todo!("translate CallExpression at Kotlin line 984");
    }
    fn ctx_query_preserves_selective_resolver_materialization_in_returned_engine_object_data(&self) {
        todo!("translate CallExpression at Kotlin line 999").todo!("translate CallExpression at Kotlin line 1066");
    }
    fn ctx_query_preserves_selective_resolver_materialization_for_merged_root_selections_in_returned_engine_object_data(&self) {
        todo!("translate CallExpression at Kotlin line 1074").todo!("translate CallExpression at Kotlin line 1143");
    }
    fn ctx_query_fails_when_selection_type_does_not_match_query_root(&self) {
        todo!("translate CallExpression at Kotlin line 1151").todo!("translate CallExpression at Kotlin line 1193");
    }
    fn ctx_mutation_executes_fields_serially(&self) {
        let events = Collections::synchronized_list(vec![]);
        todo!("translate CallExpression at Kotlin line 1207").todo!("translate CallExpression at Kotlin line 1279");
    }
    fn ctx_query_from_mutation_resolver_does_not_serialize_namespaced_query_fields(&self) {
        let q1_started = CompletableDeferred::new();
        let q2_started = CompletableDeferred::new();
        let q1_can_finish = CompletableDeferred::new();
        let parallel_observations = Collections::synchronized_list(vec![]);
        todo!("translate CallExpression at Kotlin line 1298").todo!("translate CallExpression at Kotlin line 1355");
    }
    fn regression_ctx_query_hangs_when_a_resolver_reads_an_aliased_object_selection(&self) {
        todo!("translate CallExpression at Kotlin line 1369").todo!("translate CallExpression at Kotlin line 1396");
    }
    fn regression_ctx_query_hangs_when_a_resolver_reads_an_object_selection_with_arguments(&self) {
        todo!("translate CallExpression at Kotlin line 1403").todo!("translate CallExpression at Kotlin line 1438");
    }
    fn regression_ctx_query_hangs_when_a_resolver_reads_a_plain_object_selection(&self) {
        todo!("translate CallExpression at Kotlin line 1445").todo!("translate CallExpression at Kotlin line 1472");
    }
    fn ctx_query_into_selective_field_with_nested_composite_does_not_hang(&self) {
        todo!("translate CallExpression at Kotlin line 1479").todo!("translate CallExpression at Kotlin line 1521");
    }
    fn parallel_ctx_mutations_with_disjoint_query_selections_on_same_node_complete(&self) {
        let query_resolvers_started = AtomicInteger::new();
        let both_query_resolvers_started = CompletableDeferred::new();
        todo!("translate CallExpression at Kotlin line 1532").todo!("translate CallExpression at Kotlin line 1622");
    }
    fn ctx_query_omits_a_nullable_argument_whose_variable_is_not_supplied(&self) {
        assert_subquery_receives(format!("result: seen(plain: \{}, list: \{})", omitted, supplied), map_of(todo!("translate BinaryExpression at Kotlin line 1634")), "{defaulted: argument default, list: [kept]}".to_owned());
    }
    fn ctx_query_passes_null_for_a_nullable_argument_whose_variable_is_supplied_as_null(&self) {
        assert_subquery_receives(format!("result: seen(plain: \{})", explicit_null), map_of(todo!("translate BinaryExpression at Kotlin line 1643")), "{defaulted: argument default, plain: null}".to_owned());
    }
    fn ctx_query_uses_the_argument_default_when_the_argument_variable_is_not_supplied(&self) {
        assert_subquery_receives(format!("result: seen(defaulted: \{}, plain: \{})", omitted, supplied), map_of(todo!("translate BinaryExpression at Kotlin line 1652")), "{defaulted: argument default, plain: kept}".to_owned());
    }
    fn ctx_query_uses_the_default_of_a_non_null_argument_whose_variable_is_not_supplied(&self) {
        assert_subquery_receives(format!("result: seenRequiredDefault(required: \{})", omitted), "{required: required default}".to_owned());
    }
    fn ctx_query_omits_an_input_object_argument_whose_variable_is_not_supplied(&self) {
        assert_subquery_receives(format!("result: seen(filter: \{}, plain: \{})", omitted, supplied), map_of(todo!("translate BinaryExpression at Kotlin line 1669")), "{defaulted: argument default, plain: kept}".to_owned());
    }
    fn ctx_query_omits_nullable_input_fields_whose_variables_are_not_supplied(&self) {
        assert_subquery_receives(format!("result: seen(filter: {include: \{}, exclude: \{}})", omitted_include, omitted_exclude), "{defaulted: argument default, filter: {defaulted: field default}}".to_owned());
    }
    fn ctx_query_keeps_supplied_input_fields_beside_one_whose_variable_is_not_supplied(&self) {
        assert_subquery_receives(format!("result: seen(filter: {include: \{}, exclude: \{}})", supplied, omitted), map_of(todo!("translate BinaryExpression at Kotlin line 1686")), "{defaulted: argument default, filter: {defaulted: field default, include: [A]}}".to_owned());
    }
    fn ctx_query_uses_the_input_field_default_when_the_field_variable_is_not_supplied(&self) {
        assert_subquery_receives(format!("result: seen(filter: {defaulted: \{}})", omitted), "{defaulted: argument default, filter: {defaulted: field default}}".to_owned());
    }
    fn ctx_query_passes_a_null_list_element_for_an_element_variable_that_is_not_supplied(&self) {
        assert_subquery_receives(format!("result: seen(list: [\"x\", \{}])", omitted), "{defaulted: argument default, list: [x, null]}".to_owned());
    }
    fn ctx_query_passes_a_null_nested_list_element_for_an_element_variable_that_is_not_supplied(&self) {
        assert_subquery_receives(format!("result: seen(nested: [[\{}]])", omitted), "{defaulted: argument default, nested: [[null]]}".to_owned());
    }
    fn ctx_query_passes_a_null_element_in_a_list_of_non_null_elements_for_an_element_variable_that_is_not_supplied(&self) {
        assert_subquery_receives(format!("result: seen(strict: [\"x\", \{}])", omitted), "{defaulted: argument default, strict: [x, null]}".to_owned());
    }
    fn ctx_query_uses_the_default_of_a_non_null_input_field_whose_variable_is_not_supplied(&self) {
        assert_subquery_receives(format!("result: seenRequiredDefaultFilter(filter: {required: \{}})", omitted), "{filter: {required: required field default}}".to_owned());
    }
    fn ctx_query_treats_one_variable_that_is_not_supplied_the_same_way_in_two_positions(&self) {
        assert_subquery_receives(format!("result: seen(plain: \{}, filter: {defaulted: \{}, include: \{}})", omitted, omitted, supplied), map_of(todo!("translate BinaryExpression at Kotlin line 1735")), "{defaulted: argument default, filter: {defaulted: field default, include: [A]}}".to_owned());
    }
    fn ctx_query_omits_a_nullable_argument_inside_an_inline_fragment_when_its_variable_is_not_supplied(&self) {
        assert_subquery_receives(format!("... on Query { result: seen(plain: \{}, list: \{}) }", omitted, supplied), map_of(todo!("translate BinaryExpression at Kotlin line 1744")), "{defaulted: argument default, list: [kept]}".to_owned());
    }
    fn ctx_mutation_omits_a_nullable_argument_whose_variable_is_not_supplied(&self) {
        subquery_argument_echo_module(format!("result: record(plain: \{}, list: \{})", omitted, supplied), map_of(todo!("translate BinaryExpression at Kotlin line 1753"))).todo!("translate CallExpression at Kotlin line 1754");
    }
    fn ctx_query_fails_when_a_non_null_argument_variable_is_not_supplied(&self) {
        assert_subquery_fails(format!("result: seenRequired(required: \{})", omitted));
    }
    fn ctx_query_fails_when_a_non_null_input_field_variable_is_not_supplied(&self) {
        assert_subquery_fails(format!("result: seenRequiredFilter(filter: {required: \{}})", omitted));
    }
    fn ctx_query_fails_when_an_include_directive_variable_is_not_supplied(&self) {
        assert_subquery_fails(format!("result: marker @include(if: \{})", omitted));
    }
    fn ctx_query_fails_when_a_skip_directive_variable_is_not_supplied(&self) {
        assert_subquery_fails(format!("result: marker @skip(if: \{})", omitted));
    }
    fn ctx_query_fails_as_a_whole_when_one_of_its_fields_needs_a_variable_that_is_not_supplied(&self) {
        assert_subquery_fails(format!("result: seen(plain: \"ok\") bad: seenRequired(required: \{})", omitted));
    }
    fn ctx_query_ignores_a_variable_that_is_not_supplied_on_a_field_skipped_by_a_literal_directive(&self) {
        assert_subquery_receives(format!("result: seen(plain: \"ok\") bad: seenRequired(required: \{}) @skip(if: true)", omitted), "{defaulted: argument default, plain: ok}".to_owned());
    }
    fn assert_subquery_receives(&self, subquery_selection: String, subquery_variables: HashMap<String, Option<KotlinAny>>, received: String) {
        subquery_argument_echo_module(subquery_selection, subquery_variables).todo!("translate CallExpression at Kotlin line 1802");
    }
    fn assert_subquery_fails(&self, subquery_selection: String) {
        subquery_argument_echo_module(subquery_selection, HashMap::new()).todo!("translate CallExpression at Kotlin line 1810");
    }
    fn subquery_argument_echo_module(&self, subquery_selection: String, subquery_variables: HashMap<String, Option<KotlinAny>>) -> EngineTestModule { todo!("translate CallExpression at Kotlin line 1825") }
    fn describe_received_input(&self, value: Option<KotlinAny>) -> String { todo!("translate WhenExpression at Kotlin line 1894") }
}
