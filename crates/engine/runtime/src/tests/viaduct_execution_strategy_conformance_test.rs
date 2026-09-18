// Draft only. Source core/engine/runtime/src/test/kotlin/viaduct/engine/runtime/execution/ViaductExecutionStrategyConformanceTest.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 16
pub struct ViaductExecutionStrategyConformanceTest {

}

impl ViaductExecutionStrategyConformanceTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn basic_execution(&self) {
        todo!("translate CallExpression at Kotlin line 44");
    }

    pub fn basic_serial_execution(&self) {
        todo!("translate CallExpression at Kotlin line 62");
    }

    pub fn simple_list_execution(&self) {
        todo!("translate CallExpression at Kotlin line 80");
    }

    pub fn simple_nested_list_execution(&self) {
        todo!("translate CallExpression at Kotlin line 90");
    }

    pub fn basic_union_execution(&self) {
        todo!("translate CallExpression at Kotlin line 100");
    }

    pub fn list_of_union_execution(&self) {
        todo!("translate CallExpression at Kotlin line 116");
    }

    pub fn nested_object_execution(&self) {
        todo!("translate CallExpression at Kotlin line 132");
    }

    pub fn simple_query_with_error_inside_datafetcher(&self) {
        todo!("translate CallExpression at Kotlin line 159");
    }

    pub fn simple_query_with_error_inside_datafetcher_aliased(&self) {
        todo!("translate CallExpression at Kotlin line 176");
    }

    pub fn simple_mutation_with_error_inside_datafetcher(&self) {
        todo!("translate CallExpression at Kotlin line 193");
    }

    pub fn simple_subscription_with_error_inside_datafetcher(&self) {
        todo!("translate CallExpression at Kotlin line 213");
    }

    pub fn partial_result_with_one_failing_field(&self) {
        todo!("translate CallExpression at Kotlin line 233");
    }

    pub fn partial_result_in_nested_object_with_one_field_error(&self) {
        todo!("translate CallExpression at Kotlin line 259");
    }

    pub fn return_null_for_a_non_null_field(&self) {
        todo!("translate CallExpression at Kotlin line 288");
    }

    pub fn bubbles_up_non_null_errors_to_the_nearest_nullable_field_a_single_level(&self) {
        todo!("translate CallExpression at Kotlin line 308");
    }

    pub fn bubbles_up_non_null_errors_to_the_nearest_nullable_field_multiple_levels(&self) {
        todo!("translate CallExpression at Kotlin line 332");
    }

    pub fn bubbles_non_null_errors_up_to_a_nullable_list_item(&self) {
        todo!("translate CallExpression at Kotlin line 358");
    }

    pub fn bubbles_non_null_errors_through_non_nullable_lists(&self) {
        todo!("translate CallExpression at Kotlin line 388");
    }

    pub fn non_null_exceptions_are_bubbled_when_a_field_is_null_due_to_an_error(&self) {
        todo!("translate CallExpression at Kotlin line 415");
    }

    pub fn error_occurred_during_value_serialization(&self) {
        todo!("translate CallExpression at Kotlin line 433");
    }

    pub fn list_type_execution(&self) {
        todo!("translate CallExpression at Kotlin line 453");
    }

    pub fn non_null_list_type_execution(&self) {
        todo!("translate CallExpression at Kotlin line 472");
    }

    pub fn list_field_with_empty_items(&self) {
        todo!("translate CallExpression at Kotlin line 486");
    }

    pub fn list_field_with_non_null_items_and_a_null_item(&self) {
        todo!("translate CallExpression at Kotlin line 502");
    }

    pub fn list_field_preserves_original_order_despite_asynchronous_delays(&self) {
        todo!("translate CallExpression at Kotlin line 525");
    }

    pub fn query_with_nested_list_of_objects(&self) {
        todo!("translate CallExpression at Kotlin line 573");
    }

    pub fn query_with_list_of_lists(&self) {
        todo!("translate CallExpression at Kotlin line 613");
    }

    pub fn query_with_object_containing_a_non_nullable_list_of_lists_of_objects(&self) {
        todo!("translate CallExpression at Kotlin line 652");
    }

    pub fn type_resolver_arguments_interface(&self) {
        todo!("translate CallExpression at Kotlin line 689");
    }

    pub fn type_resolver_arguments_union(&self) {
        todo!("translate CallExpression at Kotlin line 711");
    }

    pub fn datafetcher_returns_pojo(&self) {
        todo!("translate Class at Kotlin line 735");
        todo!("translate CallExpression at Kotlin line 737");
    }

    pub fn enum_type_execution(&self) {
        todo!("translate CallExpression at Kotlin line 757");
    }

    pub fn input_object_type_execution(&self) {
        todo!("translate CallExpression at Kotlin line 777");
    }

    pub fn ensure_serial_execution_of_mutations(&self) {
        let mut counter = 0;
        todo!("translate CallExpression at Kotlin line 804");
    }

    pub fn query_with_variables(&self) {
        todo!("translate CallExpression at Kotlin line 841");
    }

    pub fn execute_query_with_interface_type(&self) {
        todo!("translate CallExpression at Kotlin line 858");
    }

    pub fn execution_with_fragments_and_inline_fragments(&self) {
        todo!("translate CallExpression at Kotlin line 900");
    }

    pub fn execution_with_union_types(&self) {
        todo!("translate CallExpression at Kotlin line 942");
    }

    pub fn execution_with_union_types_fragments_can_be_spread_with_different_contextual_type_constraints(&self) {
        todo!("translate CallExpression at Kotlin line 983");
    }

    pub fn execution_with_interface_and_union_type_narrowing(&self) {
        todo!("translate CallExpression at Kotlin line 1009");
    }

    pub fn merges_fields_with_same_name_but_different_types_in_union_fragments(&self) {
        todo!("translate CallExpression at Kotlin line 1094");
    }

    pub fn conditionals_fields(&self) {
        todo!("translate CallExpression at Kotlin line 1161");
    }

    pub fn conditionals_inline_fragments(&self) {
        todo!("translate CallExpression at Kotlin line 1188");
    }

    pub fn conditionals_fragment_spreads(&self) {
        todo!("translate CallExpression at Kotlin line 1230");
    }

    pub fn conditionals_object_selections(&self) {
        todo!("translate CallExpression at Kotlin line 1297");
    }

    pub fn conditionals_unions_and_inline_fragments(&self) {
        todo!("translate CallExpression at Kotlin line 1321");
    }

    pub fn conditionals_interface_spreads(&self) {
        todo!("translate CallExpression at Kotlin line 1350");
    }

    pub fn conditionals_repeated_root_field_selections_may_use_conditional_directives(&self) {
        todo!("translate CallExpression at Kotlin line 1378");
    }

    pub fn execution_with_field_aliases(&self) {
        todo!("translate CallExpression at Kotlin line 1393");
    }

    pub fn invokes_resolvers_the_correct_number_of_times_based_on_collect_fields_grouping(&self) {
        todo!("translate CallExpression at Kotlin line 1428");
    }

    pub fn execution_with_variables_and_default_values(&self) {
        todo!("translate CallExpression at Kotlin line 1470");
    }

    pub fn execution_fails_with_missing_required_variables(&self) {
        todo!("translate CallExpression at Kotlin line 1506");
    }

    pub fn spreads_fragment_spreads_are_reusable_at_different_depths(&self) {
        todo!("translate CallExpression at Kotlin line 1526");
    }

    pub fn spreads_repeated_fragment_spreads_in_the_same_selection_are_traversed_only_once(&self) {
        todo!("translate CallExpression at Kotlin line 1550");
    }

    pub fn spreads_repeated_fragment_spreads_may_use_conditional_directives_with_variables(&self) {
        todo!("translate CallExpression at Kotlin line 1565");
    }

    pub fn spreads_abstract_abstract_spreads(&self) {
        todo!("translate CallExpression at Kotlin line 1584");
    }

    pub fn spreads_ordered_merge_of_conditional_fragment_spreads(&self) {
        todo!("translate CallExpression at Kotlin line 1614");
    }

    pub fn field_merging_simple_subselections(&self) {
        todo!("translate CallExpression at Kotlin line 1637");
    }

    pub fn field_merging_deep_objects(&self) {
        todo!("translate CallExpression at Kotlin line 1654");
    }

    pub fn field_merging_transitive_fragment_spread(&self) {
        todo!("translate CallExpression at Kotlin line 1686");
    }

    pub fn field_merging_fragment_spreads_in_subselections(&self) {
        todo!("translate CallExpression at Kotlin line 1699");
    }

    pub fn field_merging_transitive_fragment_spreads_in_subselections(&self) {
        todo!("translate CallExpression at Kotlin line 1719");
    }

    pub fn field_merging_constrained_transitive_fragment_spreads_in_subselections(&self) {
        todo!("translate CallExpression at Kotlin line 1740");
    }

    pub fn field_merging_constrained_subselections_in_conditional_fragment(&self) {
        todo!("translate CallExpression at Kotlin line 1765");
    }

    pub fn datafetcher_returns_both_data_and_errors(&self) {
        todo!("translate CallExpression at Kotlin line 1792");
    }
}
