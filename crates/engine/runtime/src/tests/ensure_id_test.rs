// Draft only. Source core/engine/runtime/src/test/kotlin/viaduct/engine/runtime/execution/EnsureIDTest.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 12
pub struct EnsureIDTest {

}

impl EnsureIDTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn a_delivery_group_keeps_its_id_after_other_groups_are_registered(&self) {
        let ensure_id = EnsureID::new();
        let first = DeferDeliveryGroup::new(ResultPath::root_path(), "first".to_owned(), None);
        let second = DeferDeliveryGroup::new(ResultPath::root_path(), "second".to_owned(), None);
        assert_eq!("0".to_owned(), ensure_id(first));
        assert_eq!("1".to_owned(), ensure_id(second));
        assert_eq!("0".to_owned(), ensure_id(first));
        assert_eq!("1".to_owned(), ensure_id(second));
    }

    pub fn delivery_groups_with_identical_contents_receive_distinct_ids(&self) {
        let ensure_id = EnsureID::new();
        let parent = DeferDeliveryGroup::new(ResultPath::root_path(), "parent".to_owned(), None);
        let path = ResultPath::root_path()::segment("items".to_owned())::segment(1);
        let first = DeferDeliveryGroup::new(path, "details".to_owned(), parent);
        let second = DeferDeliveryGroup::new(path, "details".to_owned(), parent);
        assert_eq!("0".to_owned(), ensure_id(first));
        assert_eq!("1".to_owned(), ensure_id(second));
    }

    pub fn allocator_instances_have_independent_id_sequences(&self) {
        let first_allocator = EnsureID::new();
        let second_allocator = EnsureID::new();
        let first = DeferDeliveryGroup::new(ResultPath::root_path(), None, None);
        let second = DeferDeliveryGroup::new(ResultPath::root_path(), None, None);
        assert_eq!("0".to_owned(), first_allocator(first));
        assert_eq!("1".to_owned(), first_allocator(second));
        assert_eq!("0".to_owned(), second_allocator(second));
        assert_eq!("1".to_owned(), second_allocator(first));
        assert_eq!("0".to_owned(), first_allocator(first));
    }

    pub fn concurrent_callers_reuse_ids_for_the_same_groups(&self) {
        let ensure_id = EnsureID::new();
        let groups = todo!("translate CallExpression at Kotlin line 54");
        let results = todo!("translate CallExpression at Kotlin line 56");
        let expected_ids = groups.indices.map(todo!("translate CallableReferenceExpression at Kotlin line 58"));
        results.todo!("translate CallExpression at Kotlin line 59");
        assert_eq!("100".to_owned(), ensure_id(DeferDeliveryGroup::new(ResultPath::root_path(), "next".to_owned(), None)));
    }

    pub fn concurrent_callers_assign_unique_ids_to_distinct_groups(&self) {
        let ensure_id = EnsureID::new();
        let groups_by_caller = todo!("translate CallExpression at Kotlin line 66");
        let results = todo!("translate CallExpression at Kotlin line 70");
        let ids = results.flatten();
        ids.should_contain_exactly_in_any_order(ids.indices.map(todo!("translate CallableReferenceExpression at Kotlin line 75")));
        groups_by_caller.flatten().zip(ids).todo!("translate CallExpression at Kotlin line 76");
    }

    fn run_concurrently<T>(&self, callers: i32, action: Box<dyn Fn(i32) -> T>) -> Vec<T> {
        let executor = Executors::new_fixed_thread_pool(callers);
        let barrier = CyclicBarrier::new(callers);
        return todo!("translate TryExpression at Kotlin line 87");
    }
}
