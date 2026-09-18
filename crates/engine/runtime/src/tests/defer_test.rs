// Draft only. Source core/engine/runtime/src/test/kotlin/viaduct/engine/runtime/execution/DeferTest.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 15
pub struct DeferTest {

}

impl DeferTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn same_directive_and_label(&self) {
        let directive = Directive::new_directive()::name("defer".to_owned())::build();
        let first = Defer::new("same".to_owned(), directive);
        let second = Defer::new("same".to_owned(), directive);
        assert_eq!(first, second);
        assert_eq!(1, set_of(first, second).len());
    }

    pub fn distinct_directives_with_the_same_label(&self) {
        let first = mk_defer("same".to_owned());
        let second = mk_defer("same".to_owned());
        assert_not_equals(first, second);
        assert_eq!(2, set_of(first, second).len());
    }

    pub fn distinct_unlabeled_directives(&self) {
        let first = mk_defer(None);
        let second = mk_defer(None);
        assert_not_equals(first, second);
    }

    pub fn different_labels_on_the_same_directive(&self) {
        let directive = Directive::new_directive()::name("defer".to_owned())::build();
        assert_not_equals(Defer::new("first".to_owned(), directive), Defer::new("second".to_owned(), directive));
    }

    pub fn equal_defer_usages(&self) {
        let directive = Directive::new_directive()::name("defer".to_owned())::build();
        let parent_directive = Directive::new_directive()::name("defer".to_owned())::build();
        let first = DeferUsage::new(Defer::new("child".to_owned(), directive), DeferUsage::new(Defer::new("parent".to_owned(), parent_directive), None));
        let second = DeferUsage::new(Defer::new("child".to_owned(), directive), DeferUsage::new(Defer::new("parent".to_owned(), parent_directive), None));
        assert_eq!(first, second);
    }

    pub fn defer_usages_distinguish_parent_contexts(&self) {
        let defer = mk_defer("child".to_owned());
        let parent = DeferUsage::new(mk_defer("parent".to_owned()), None);
        assert_not_equals(DeferUsage::new(defer, None), DeferUsage::new(defer, parent));
    }
}

pub struct DeferTest_WorkTests {

}

impl DeferTest_WorkTests {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn pruning_null_targets_preserves_pending_targets_and_shared_work(&self) { todo!("translate CallExpression at Kotlin line 72") }

    pub fn null_result_discards_all_work_and_unchanged_data_retains_work_identity(&self) {
        let group = DeferDeliveryGroup::new(ResultPath::parse("/viewer".to_owned()), "later".to_owned(), None);
        let work = Work::new(set_of(group), vec![task(group)]);
        let data = map_of(todo!("translate BinaryExpression at Kotlin line 101"));
        assert_same(work, work.retain_for_data(data, data, ResultPath::root_path()));
        assert_eq!(Work::empty, work.retain_for_data(data, None, ResultPath::root_path()));
        assert_eq!(Work::empty, work.retain_for_data(data, map_of(todo!("translate BinaryExpression at Kotlin line 104")), ResultPath::root_path()));
    }

    pub fn adding_empty_work_reuses_the_existing_instance(&self) {
        let group = DeferDeliveryGroup::new(ResultPath::root_path(), "details".to_owned(), None);
        let work = Work::new(set_of(group), vec![task(group)]);
        assert_same(work, work + Work::empty);
        assert_same(work, work + Work::new(HashSet::new(), vec![]));
        assert_same(Work::empty, Work::empty + Work::empty);
    }

    pub fn combining_work_deduplicates_groups_by_identity_and_retains_every_task(&self) {
        let first = DeferDeliveryGroup::new(ResultPath::root_path(), "details".to_owned(), None);
        let second = DeferDeliveryGroup::new(ResultPath::root_path(), "details".to_owned(), None);
        let first_task = task(first);
        let second_task = task(first, second);
        let left = Work::new(set_of(first), vec![first_task]);
        let right = Work::new(set_of(first, second), vec![second_task]);
        let combined = left + right;
        combined.groups.should_contain_exactly(first, second);
        combined.tasks.should_contain_exactly(first_task, second_task);
        left.groups.should_contain_exactly(first);
        left.tasks.should_contain_exactly(first_task);
        right.groups.should_contain_exactly(first, second);
    }

    pub fn tasks_run_only_when_invoked_and_return_nested_work(&self) { todo!("translate CallExpression at Kotlin line 137") }

    pub fn collected_fields_aggregate_work_through_nested_lists(&self) {
        let first = DeferDeliveryGroup::new(ResultPath::root_path()::segment("items".to_owned())::segment(0)::segment(0), "details".to_owned(), None);
        let second = DeferDeliveryGroup::new(ResultPath::root_path()::segment("items".to_owned())::segment(1)::segment(0), "details".to_owned(), None);
        let first_task = task(first);
        let second_task = task(second);
        let first_object = FieldCompletionResult::ObjectResult::new(map_of(todo!("translate BinaryExpression at Kotlin line 161")), true, Work::new(set_of(first), vec![first_task]));
        let second_object = FieldCompletionResult::ObjectResult::new(map_of(todo!("translate BinaryExpression at Kotlin line 162")), true, Work::new(set_of(second), vec![second_task]));
        let first_list = FieldCompletionResult::ListResult::new(vec![first_object.value], vec![first_object], true);
        let second_list = FieldCompletionResult::ListResult::new(vec![second_object.value, None], vec![second_object, FieldCompletionResult::NullResult::new(true)], true);
        let items = FieldCompletionResult::ListResult::new(vec![first_list.value, second_list.value], vec![first_list, second_list], true);
        let result = ExecutionPlanResult::from_field_results(linked_map_of(todo!("translate BinaryExpression at Kotlin line 168"), todo!("translate BinaryExpression at Kotlin line 168")));
        result.data.keys.to_list().should_contain_exactly("scalar".to_owned(), "items".to_owned());
        assert_eq!(map_of(todo!("translate BinaryExpression at Kotlin line 172"), todo!("translate BinaryExpression at Kotlin line 172")), result.data);
        result.work.groups.should_contain_exactly(first, second);
        result.work.tasks.should_contain_exactly(first_task, second_task);
    }

    pub fn null_field_results_retain_work_from_surviving_siblings(&self) {
        let group = DeferDeliveryGroup::new(ResultPath::root_path()::segment("sibling".to_owned()), "details".to_owned(), None);
        let sibling_work = Work::new(set_of(group), vec![task(group)]);
        let result = ExecutionPlanResult::from_field_results(linked_map_of(todo!("translate BinaryExpression at Kotlin line 184"), todo!("translate BinaryExpression at Kotlin line 185")));
        assert_eq!(map_of(todo!("translate BinaryExpression at Kotlin line 189"), todo!("translate BinaryExpression at Kotlin line 189")), result.data);
        assert_eq!(sibling_work, result.work);
    }

    pub fn object_result_factory_carries_supplied_work(&self) { todo!("translate CallExpression at Kotlin line 195") }

    pub fn failed_execution_group_results_require_errors(&self) {
        todo!("translate CallExpression at Kotlin line 212");
    }

    fn task(&self, groups: DeferDeliveryGroup) -> ExecutionGroupTask { todo!("translate CallExpression at Kotlin line 218") }
}
