// Draft only. Source core/engine/runtime/src/test/kotlin/viaduct/engine/runtime/execution/GetPendingEntriesTest.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 9
pub struct GetPendingEntriesTest {

}

impl GetPendingEntriesTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn no_new_groups_produces_no_pending_entries(&self) {
        let ctx = mk_execution_parameters();
        GetPendingEntries::new(ctx, vec![])::should_be_empty();
    }

    pub fn entries_preserve_group_order_paths_and_optional_labels(&self) {
        let ctx = mk_execution_parameters();
        let path = ResultPath::root_path()::segment("aliasedItems".to_owned());
        let groups = vec![DeferDeliveryGroup::new(path.segment(1), None, None), DeferDeliveryGroup::new(path.segment(0), "".to_owned(), None), DeferDeliveryGroup::new(path.segment(2), "details".to_owned(), None)];
        GetPendingEntries::new(ctx, groups)::todo!("translate CallExpression at Kotlin line 27")::should_contain_exactly(map_of(todo!("translate BinaryExpression at Kotlin line 28"), todo!("translate BinaryExpression at Kotlin line 28")), map_of(todo!("translate BinaryExpression at Kotlin line 29"), todo!("translate BinaryExpression at Kotlin line 29"), todo!("translate BinaryExpression at Kotlin line 29")), map_of(todo!("translate BinaryExpression at Kotlin line 30"), todo!("translate BinaryExpression at Kotlin line 30"), todo!("translate BinaryExpression at Kotlin line 30")));
    }

    pub fn later_calls_reuse_existing_ids_and_allocate_new_ones(&self) {
        let ctx = mk_execution_parameters();
        let first = DeferDeliveryGroup::new(ResultPath::root_path(), "first".to_owned(), None);
        let second = DeferDeliveryGroup::new(ResultPath::root_path(), "second".to_owned(), None);
        assert_eq!("0".to_owned(), GetPendingEntries::new(ctx, vec![first])::single()::id);
        GetPendingEntries::new(ctx, vec![second, first])::todo!("translate CallExpression at Kotlin line 41")::should_contain_exactly("1".to_owned(), "0".to_owned());
    }

    pub fn separate_groups_with_identical_paths_and_labels_have_distinct_ids(&self) {
        let ctx = mk_execution_parameters();
        let first = DeferDeliveryGroup::new(ResultPath::root_path(), None, None);
        let second = DeferDeliveryGroup::new(ResultPath::root_path(), None, None);
        GetPendingEntries::new(ctx, vec![first, second])::todo!("translate CallExpression at Kotlin line 50")::should_contain_exactly("0".to_owned(), "1".to_owned());
    }
}
