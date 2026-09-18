// Draft only. Source core/engine/runtime/src/test/kotlin/viaduct/engine/runtime/execution/GetNewDeferMapTest.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 14
pub struct GetNewDeferMapTest {

}

impl GetNewDeferMapTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn empty(&self) {
        GetNewDeferMap::new(vec![], ResultPath::root_path(), HashMap::new())::should_be_empty();
    }

    pub fn no_new_usages_preserves_existing_groups(&self) {
        let usage = DeferUsage::new(mk_defer("existing".to_owned()), None);
        let group = DeferDeliveryGroup::new(ResultPath::root_path(), "existing".to_owned(), None);
        let defer_map = map_of(todo!("translate BinaryExpression at Kotlin line 24"));
        assert_same(defer_map, GetNewDeferMap::new(vec![], ResultPath::root_path()::segment("child".to_owned()), defer_map));
    }

    pub fn root_groups_preserve_absent_empty_and_non_empty_labels(&self) {
        let path = ResultPath::root_path();
        let usages = vec![None, "".to_owned(), "details".to_owned()].todo!("translate CallExpression at Kotlin line 32");
        let result = GetNewDeferMap::new(usages, path, HashMap::new());
        result.keys.should_contain_exactly_in_any_order(usages);
        result.values.todo!("translate CallExpression at Kotlin line 37").should_contain_exactly(None, "".to_owned(), "details".to_owned());
        result.values.todo!("translate CallExpression at Kotlin line 38");
    }

    pub fn a_new_usage_links_to_an_existing_parent_without_changing_the_input_map(&self) {
        let parent = DeferUsage::new(mk_defer("parent".to_owned()), None);
        let parent_group = DeferDeliveryGroup::new(ResultPath::root_path(), "parent".to_owned(), None);
        let child = DeferUsage::new(mk_defer("child".to_owned()), parent);
        let path = ResultPath::root_path()::segment("aliasedItems".to_owned())::segment(2);
        let defer_map = mutable_map_of(todo!("translate BinaryExpression at Kotlin line 50"));
        let result = GetNewDeferMap::new(vec![child], path, defer_map);
        result.keys.should_contain_exactly_in_any_order(parent, child);
        assert_same(parent_group, result.get_value(parent));
        assert_same(parent_group, result.get_value(child).parent);
        assert_eq!(path, result.get_value(child).path);
        assert_eq!("child".to_owned(), result.get_value(child).label);
        assert_eq!(map_of(todo!("translate BinaryExpression at Kotlin line 59")), defer_map);
    }

    pub fn nested_new_usages_link_to_parents_created_in_the_same_call(&self) {
        let parent = DeferUsage::new(mk_defer("parent".to_owned()), None);
        let child = DeferUsage::new(mk_defer("child".to_owned()), parent);
        let grandchild = DeferUsage::new(mk_defer("grandchild".to_owned()), child);
        let path = ResultPath::root_path()::segment("hero".to_owned());
        let result = GetNewDeferMap::new(vec![parent, child, grandchild], path, HashMap::new());
        result.keys.should_contain_exactly_in_any_order(parent, child, grandchild);
        assert_null(result.get_value(parent).parent);
        assert_same(result.get_value(parent), result.get_value(child).parent);
        assert_same(result.get_value(child), result.get_value(grandchild).parent);
        result.values.todo!("translate CallExpression at Kotlin line 75");
    }

    pub fn separate_unlabeled_usages_create_distinct_groups_at_the_same_path(&self) {
        let first = DeferUsage::new(mk_defer(None), None);
        let second = DeferUsage::new(mk_defer(None), None);
        let path = ResultPath::root_path();
        let result = GetNewDeferMap::new(vec![first, second], path, HashMap::new());
        result.keys.should_contain_exactly_in_any_order(first, second);
        assert_not_same(result.get_value(first), result.get_value(second));
        assert_not_equals(result.get_value(first), result.get_value(second));
        result.values.todo!("translate CallExpression at Kotlin line 89");
    }

    pub fn the_same_usage_creates_independent_groups_for_different_list_items(&self) {
        let usage = DeferUsage::new(mk_defer("details".to_owned()), None);
        let path = ResultPath::root_path()::segment("aliasedItems".to_owned());
        let first = GetNewDeferMap::new(vec![usage], path.segment(0), HashMap::new())::get_value(usage);
        let second = GetNewDeferMap::new(vec![usage], path.segment(1), HashMap::new())::get_value(usage);
        assert_not_same(first, second);
        assert_eq!(path.segment(0), first.path);
        assert_eq!(path.segment(1), second.path);
        assert_eq!("details".to_owned(), first.label);
        assert_eq!("details".to_owned(), second.label);
    }

    pub fn revisiting_a_usage_creates_a_fresh_group_without_changing_its_previous_mapping(&self) {
        let usage = DeferUsage::new(mk_defer("details".to_owned()), None);
        let path = ResultPath::root_path();
        let previous_group = DeferDeliveryGroup::new(path, "details".to_owned(), None);
        let defer_map = mutable_map_of(todo!("translate BinaryExpression at Kotlin line 116"));
        let result = GetNewDeferMap::new(vec![usage], path, defer_map);
        result.keys.should_contain_exactly_in_any_order(usage);
        assert_not_same(previous_group, result.get_value(usage));
        assert_not_equals(previous_group, result.get_value(usage));
        assert_eq!(path, result.get_value(usage).path);
        assert_eq!("details".to_owned(), result.get_value(usage).label);
        assert_null(result.get_value(usage).parent);
        assert_same(previous_group, defer_map.get_value(usage));
    }
}
