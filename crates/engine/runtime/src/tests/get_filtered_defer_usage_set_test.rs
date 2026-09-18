// Draft only. Source core/engine/runtime/src/test/kotlin/viaduct/engine/runtime/execution/GetFilteredDeferUsageSetTest.kt
use std::collections::{HashMap, HashSet};
use crate::constraints::Constraints;

// Kotlin line 11
pub struct GetFilteredDeferUsageSetTest {

}

impl GetFilteredDeferUsageSetTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn empty_input_returns_no_usages(&self) {
        GetFilteredDeferUsageSet::new(vec![])::should_be_empty();
    }

    pub fn a_non_deferred_field_returns_no_usages(&self) {
        GetFilteredDeferUsageSet::new(field_details(None))::should_be_empty();
    }

    pub fn a_deferred_field_retains_its_usage(&self) {
        let usage = DeferUsage::new(mk_defer("A".to_owned()), None);
        GetFilteredDeferUsageSet::new(field_details(usage))::should_contain_exactly_in_any_order(usage);
    }

    pub fn a_non_deferred_occurrence_overrides_usages_on_both_sides(&self) {
        let a = DeferUsage::new(mk_defer("A".to_owned()), None);
        let b = DeferUsage::new(mk_defer("B".to_owned()), None);
        GetFilteredDeferUsageSet::new(field_details(a, None, b))::should_be_empty();
    }

    pub fn repeated_occurrences_of_the_same_usage_are_deduplicated(&self) {
        let usage = DeferUsage::new(mk_defer("A".to_owned()), None);
        GetFilteredDeferUsageSet::new(field_details(usage, usage, usage.copy()))::should_contain_exactly_in_any_order(usage);
    }

    pub fn separate_unlabeled_defers_remain_distinct(&self) {
        let a = DeferUsage::new(mk_defer(None), None);
        let b = DeferUsage::new(mk_defer(None), None);
        GetFilteredDeferUsageSet::new(field_details(a, b))::should_contain_exactly_in_any_order(a, b);
    }

    pub fn a_parent_usage_masks_a_child_listed_first(&self) {
        let parent = DeferUsage::new(mk_defer("parent".to_owned()), None);
        let child = DeferUsage::new(mk_defer("child".to_owned()), parent);
        GetFilteredDeferUsageSet::new(field_details(child, parent))::should_contain_exactly_in_any_order(parent);
    }

    pub fn an_ancestor_masks_a_descendant_even_when_its_immediate_parent_is_absent(&self) {
        let a = DeferUsage::new(mk_defer("A".to_owned()), None);
        let b = DeferUsage::new(mk_defer("B".to_owned()), a);
        let c = DeferUsage::new(mk_defer("C".to_owned()), b);
        GetFilteredDeferUsageSet::new(field_details(c, a))::should_contain_exactly_in_any_order(a);
    }

    pub fn a_usage_is_retained_when_none_of_its_ancestors_select_the_field(&self) {
        let a = DeferUsage::new(mk_defer("A".to_owned()), None);
        let b = DeferUsage::new(mk_defer("B".to_owned()), a);
        let c = DeferUsage::new(mk_defer("C".to_owned()), b);
        GetFilteredDeferUsageSet::new(field_details(c))::should_contain_exactly_in_any_order(c);
    }

    pub fn sibling_usages_remain_distinct_when_their_parent_does_not_select_the_field(&self) {
        let parent = DeferUsage::new(mk_defer("parent".to_owned()), None);
        let a = DeferUsage::new(mk_defer("A".to_owned()), parent);
        let b = DeferUsage::new(mk_defer("B".to_owned()), parent);
        GetFilteredDeferUsageSet::new(field_details(a, b))::should_contain_exactly_in_any_order(a, b);
    }

    pub fn the_same_directive_in_different_parent_contexts_remains_distinct(&self) {
        let defer = mk_defer("shared".to_owned());
        let a = DeferUsage::new(defer, DeferUsage::new(mk_defer("A".to_owned()), None));
        let b = DeferUsage::new(defer, DeferUsage::new(mk_defer("B".to_owned()), None));
        GetFilteredDeferUsageSet::new(field_details(a, b))::should_contain_exactly_in_any_order(a, b);
    }

    pub fn filtering_preserves_all_original_field_occurrences_and_their_usages(&self) {
        let parent = DeferUsage::new(mk_defer("parent".to_owned()), None);
        let child = DeferUsage::new(mk_defer("child".to_owned()), parent);
        let fields = field_details(child, parent, child).to_mutable_list();
        let original = fields.to_list();
        GetFilteredDeferUsageSet::new(fields)::should_contain_exactly_in_any_order(parent);
        fields.should_contain_exactly(original);
        fields.todo!("translate CallExpression at Kotlin line 106").should_contain_exactly(child, parent, child);
    }

    fn field_details(&self, usages: Option<DeferUsage>) -> Vec<FieldDetails> { usages.todo!("translate CallExpression at Kotlin line 158") }
}

pub struct GetFilteredDeferUsageSetTest_GraphQLJsTests {

}

impl GetFilteredDeferUsageSetTest_GraphQLJsTests {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn a_non_deferred_occurrence_overrides_a_deferred_occurrence_listed_first(&self) {
        let usage = DeferUsage::new(mk_defer("A".to_owned()), None);
        GetFilteredDeferUsageSet::new(field_details(usage, None))::should_be_empty();
    }

    pub fn a_non_deferred_occurrence_overrides_a_deferred_occurrence_listed_last(&self) {
        let usage = DeferUsage::new(mk_defer("A".to_owned()), None);
        GetFilteredDeferUsageSet::new(field_details(None, usage))::should_be_empty();
    }

    pub fn a_parent_usage_masks_its_child(&self) {
        let parent = DeferUsage::new(mk_defer("parent".to_owned()), None);
        let child = DeferUsage::new(mk_defer("child".to_owned()), parent);
        GetFilteredDeferUsageSet::new(field_details(parent, child))::should_contain_exactly_in_any_order(parent);
    }

    pub fn nested_defers_retain_only_the_outermost_usage_in_any_occurrence_order(&self) {
        let a = DeferUsage::new(mk_defer("A".to_owned()), None);
        let b = DeferUsage::new(mk_defer("B".to_owned()), a);
        let c = DeferUsage::new(mk_defer("C".to_owned()), b);
        let orders = vec![vec![a, b, c], vec![a, c, b], vec![b, a, c], vec![b, c, a], vec![c, a, b], vec![c, b, a]];
        todo!("translate ForExpression at Kotlin line 141");
    }

    pub fn masking_one_branch_preserves_a_usage_from_another_branch_at_a_different_depth(&self) {
        let a = DeferUsage::new(mk_defer("A".to_owned()), None);
        let b = DeferUsage::new(mk_defer("B".to_owned()), a);
        let c = DeferUsage::new(mk_defer("C".to_owned()), None);
        let d = DeferUsage::new(mk_defer("D".to_owned()), c);
        GetFilteredDeferUsageSet::new(field_details(b, d, a))::should_contain_exactly_in_any_order(a, d);
    }
}
