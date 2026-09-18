// Draft only. Source core/engine/runtime/src/test/kotlin/viaduct/engine/runtime/execution/WorkGraphTest.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 13
pub struct WorkGraphTest {

}

impl WorkGraphTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn empty_work_terminates(&self) {
        let graph = WorkGraph::new(Work::empty);
        graph.mark_initial_groups_pending().should_be_empty();
        graph.claim_tasks().should_be_empty();
        graph.process_pending_groups().should_contain_exactly(WorkEvent::terminated);
        assert_false(graph.has_pending_groups());
    }

    pub fn empty_ancestors_make_their_nonempty_descendants_pending(&self) {
        let parent = group("parent".to_owned());
        let middle = group("middle".to_owned(), parent);
        let child = group("child".to_owned(), middle);
        let task = task(child);
        let graph = WorkGraph::new(work(task));
        graph.mark_initial_groups_pending().should_contain_exactly(child);
        graph.mark_initial_groups_pending().should_be_empty();
        graph.claim_tasks().should_contain_exactly(task);
    }

    pub fn child_tasks_can_be_claimed_after_their_parent_succeeds(&self) {
        let parent = group("parent".to_owned());
        let child = group("child".to_owned(), parent);
        let parent_task = task(parent);
        let child_task = task(child);
        let graph = WorkGraph::new(work(parent_task, child_task));
        let parent_result = result("parent".to_owned());
        assert_false(graph.can_discard(child_task));
        graph.mark_initial_groups_pending().should_contain_exactly(parent);
        graph.claim_tasks().should_contain_exactly(parent_task);
        graph.complete_tasks(vec![todo!("translate BinaryExpression at Kotlin line 49")]);
        graph.process_pending_groups().should_contain_exactly(values(parent, parent_task, parent_result), WorkEvent::GroupSuccess::new(parent, vec![child]));
        graph.claim_tasks().should_contain_exactly(child_task);
        assert!(graph.has_pending_groups());
    }

    pub fn groups_with_already_delivered_results_are_skipped_and_make_their_children_pending(&self) {
        let parent = group("parent".to_owned());
        let child = group("child".to_owned(), parent);
        let grandchild = group("grandchild".to_owned(), child);
        let shared = task(parent, child);
        let nested = task(grandchild);
        let graph = WorkGraph::new(work(shared, nested));
        let shared_result = result("shared".to_owned());
        let nested_result = result("nested".to_owned());
        graph.mark_initial_groups_pending().should_contain_exactly(parent);
        graph.claim_tasks().should_contain_exactly(shared);
        graph.complete_tasks(vec![todo!("translate BinaryExpression at Kotlin line 69")]);
        graph.process_pending_groups().should_contain_exactly(values(parent, shared, shared_result), WorkEvent::GroupSuccess::new(parent, vec![grandchild]));
        assert!(graph.can_discard(shared));
        assert_false(graph.can_discard(nested));
        graph.mark_initial_groups_pending().should_be_empty();
        graph.claim_tasks().should_contain_exactly(nested);
        graph.complete_tasks(vec![todo!("translate BinaryExpression at Kotlin line 76")]);
        graph.process_pending_groups().should_contain_exactly(values(grandchild, nested, nested_result), WorkEvent::GroupSuccess::new(grandchild, vec![]), WorkEvent::terminated);
    }

    pub fn a_shared_task_is_claimed_only_once(&self) {
        let a = group("A".to_owned());
        let b = group("B".to_owned());
        let shared = task(a, b);
        let graph = WorkGraph::new(work(shared, shared));
        graph.mark_initial_groups_pending().should_contain_exactly(a, b);
        graph.claim_tasks().should_contain_exactly(shared);
        graph.claim_tasks().should_be_empty();
    }

    pub fn shared_results_are_delivered_once_under_the_longest_announced_path(&self) {
        let a = group("A".to_owned());
        let b = group("B".to_owned(), ResultPath::root_path()::segment("items".to_owned())::segment(0));
        let shared = task(a, b, b.path);
        let remaining = task(a);
        let graph = WorkGraph::new(work(shared, remaining));
        let shared_result = result("shared".to_owned());
        let remaining_result = result("remaining".to_owned());
        graph.mark_initial_groups_pending();
        graph.claim_tasks().should_contain_exactly_in_any_order(shared, remaining);
        graph.complete_tasks(vec![todo!("translate BinaryExpression at Kotlin line 108")]);
        graph.process_pending_groups().should_contain_exactly(values(b, shared, shared_result), WorkEvent::GroupSuccess::new(b, vec![]));
        assert!(graph.has_pending_groups());
        assert_false(graph.can_discard(shared));
        graph.complete_tasks(vec![todo!("translate BinaryExpression at Kotlin line 113")]);
        graph.process_pending_groups().should_contain_exactly(values(a, remaining, remaining_result), WorkEvent::GroupSuccess::new(a, vec![]), WorkEvent::terminated);
        assert_false(graph.has_pending_groups());
        assert!(graph.can_discard(shared));
    }

    pub fn duplicate_completions_within_a_batch_are_rejected(&self) {
        let group = group("A".to_owned());
        let task = task(group);
        let graph = WorkGraph::new(work(task));
        let completed = result("field".to_owned());
        let duplicate = result("replacement".to_owned());
        graph.mark_initial_groups_pending();
        graph.claim_tasks();
        todo!("translate CallExpression at Kotlin line 129");
    }

    pub fn duplicate_completions_after_delivery_are_rejected_without_replacing_the_shared_result(&self) {
        let a = group("A".to_owned());
        let b = group("B".to_owned(), ResultPath::root_path()::segment("hero".to_owned()));
        let shared = task(a, b, b.path);
        let remaining = task(a);
        let graph = WorkGraph::new(work(shared, remaining));
        let shared_result = result("shared".to_owned());
        let remaining_result = result("remaining".to_owned());
        graph.mark_initial_groups_pending();
        graph.claim_tasks().should_contain_exactly_in_any_order(shared, remaining);
        graph.complete_tasks(vec![todo!("translate BinaryExpression at Kotlin line 143")]);
        graph.process_pending_groups().should_contain_exactly(values(b, shared, shared_result), WorkEvent::GroupSuccess::new(b, vec![]));
        let duplicate = ExecutionGroupResult::new(None, vec![error("duplicate".to_owned())], Work::empty);
        todo!("translate CallExpression at Kotlin line 147");
        graph.complete_tasks(vec![todo!("translate BinaryExpression at Kotlin line 149")]);
        graph.claim_tasks().should_be_empty();
        graph.process_pending_groups().should_contain_exactly(values(a, remaining, remaining_result), WorkEvent::GroupSuccess::new(a, vec![]), WorkEvent::terminated);
        assert_false(graph.has_pending_groups());
    }

    pub fn nested_work_extends_an_existing_group_before_it_succeeds(&self) {
        let group = group("A".to_owned());
        let initial = task(group);
        let extension = task(group);
        let graph = WorkGraph::new(work(initial));
        let initial_result = result("initial".to_owned(), work(extension));
        let extension_result = result("extension".to_owned());
        graph.mark_initial_groups_pending();
        graph.claim_tasks();
        graph.complete_tasks(vec![todo!("translate BinaryExpression at Kotlin line 170")]);
        graph.process_pending_groups().should_be_empty();
        graph.claim_tasks().should_contain_exactly(extension);
        graph.complete_tasks(vec![todo!("translate BinaryExpression at Kotlin line 174")]);
        graph.process_pending_groups().should_contain_exactly(values(group, initial, initial_result), values(group, extension, extension_result), WorkEvent::GroupSuccess::new(group, vec![]), WorkEvent::terminated);
    }

    pub fn new_child_groups_become_pending_when_their_parent_succeeds(&self) {
        let parent = group("parent".to_owned());
        let child = group("child".to_owned(), parent);
        let initial = task(parent);
        let nested = task(child);
        let graph = WorkGraph::new(work(initial));
        let completed = result("parent".to_owned(), work(nested));
        graph.mark_initial_groups_pending();
        graph.claim_tasks();
        graph.complete_tasks(vec![todo!("translate BinaryExpression at Kotlin line 194")]);
        graph.process_pending_groups().should_contain_exactly(values(parent, initial, completed), WorkEvent::GroupSuccess::new(parent, vec![child]));
        graph.claim_tasks().should_contain_exactly(nested);
    }

    pub fn failed_groups_allow_discarding_only_tasks_with_no_surviving_group(&self) {
        let a = group("A".to_owned());
        let b = group("B".to_owned());
        let child = group("child".to_owned(), a);
        let failure = task(a);
        let unshared = task(a);
        let shared = task(a, b);
        let nested = task(child);
        let graph = WorkGraph::new(work(failure, unshared, shared, nested));
        let errors = vec![error("failed".to_owned())];
        graph.mark_initial_groups_pending();
        graph.claim_tasks().should_contain_exactly_in_any_order(failure, unshared, shared);
        graph.complete_tasks(vec![todo!("translate BinaryExpression at Kotlin line 214")]);
        graph.process_pending_groups().should_contain_exactly(WorkEvent::GroupFailure::new(a, errors));
        assert!(graph.can_discard(unshared));
        assert!(graph.can_discard(nested));
        assert_false(graph.can_discard(shared));
        assert!(graph.has_pending_groups());
    }

    pub fn nested_work_from_shared_tasks_suppresses_failed_branches_and_completes_surviving_groups(&self) {
        let a = group("A".to_owned());
        let b = group("B".to_owned());
        let blocked_child = group("blocked child".to_owned(), a);
        let surviving_child = group("surviving child".to_owned(), b);
        let failure = task(a);
        let shared = task(a, b);
        let extension = task(a, b);
        let blocked = task(blocked_child);
        let nested = task(surviving_child);
        let graph = WorkGraph::new(work(failure, shared));
        let errors = vec![error("failed".to_owned())];
        let shared_result = result("shared".to_owned(), work(extension, blocked, nested));
        let extension_result = result("extension".to_owned());
        let nested_result = result("nested".to_owned());
        graph.mark_initial_groups_pending().should_contain_exactly(a, b);
        graph.claim_tasks().should_contain_exactly_in_any_order(failure, shared);
        graph.complete_tasks(vec![todo!("translate BinaryExpression at Kotlin line 241")]);
        graph.process_pending_groups().should_contain_exactly(WorkEvent::GroupFailure::new(a, errors));
        graph.complete_tasks(vec![todo!("translate BinaryExpression at Kotlin line 244")]);
        assert!(graph.can_discard(blocked));
        assert_false(graph.can_discard(extension));
        graph.process_pending_groups().should_be_empty();
        graph.claim_tasks().should_contain_exactly(extension);
        graph.complete_tasks(vec![todo!("translate BinaryExpression at Kotlin line 250")]);
        graph.process_pending_groups().should_contain_exactly(values(b, shared, shared_result), values(b, extension, extension_result), WorkEvent::GroupSuccess::new(b, vec![surviving_child]));
        graph.claim_tasks().should_contain_exactly(nested);
        graph.complete_tasks(vec![todo!("translate BinaryExpression at Kotlin line 257")]);
        graph.process_pending_groups().should_contain_exactly(values(surviving_child, nested, nested_result), WorkEvent::GroupSuccess::new(surviving_child, vec![]), WorkEvent::terminated);
        assert!(graph.can_discard(blocked));
        assert_false(graph.has_pending_groups());
    }

    pub fn discardable_task_completions_cannot_add_work_to_a_surviving_group(&self) {
        let a = group("A".to_owned());
        let b = group("B".to_owned());
        let failure = task(a);
        let late = task(a);
        let survivor = task(b);
        let extension = task(b);
        let graph = WorkGraph::new(work(failure, late, survivor));
        let errors = vec![error("failed".to_owned())];
        let survivor_result = result("survivor".to_owned());
        graph.mark_initial_groups_pending();
        graph.claim_tasks().should_contain_exactly_in_any_order(failure, late, survivor);
        graph.complete_tasks(vec![todo!("translate BinaryExpression at Kotlin line 280")]);
        graph.process_pending_groups().should_contain_exactly(WorkEvent::GroupFailure::new(a, errors));
        assert!(graph.can_discard(late));
        graph.complete_tasks(vec![todo!("translate BinaryExpression at Kotlin line 284")]);
        graph.claim_tasks().should_be_empty();
        graph.process_pending_groups().should_be_empty();
        assert!(graph.can_discard(late));
        graph.complete_tasks(vec![todo!("translate BinaryExpression at Kotlin line 289")]);
        graph.process_pending_groups().should_contain_exactly(values(b, survivor, survivor_result), WorkEvent::GroupSuccess::new(b, vec![]), WorkEvent::terminated);
        assert_false(graph.has_pending_groups());
    }

    pub fn failures_in_a_completion_batch_cannot_own_shared_values(&self) {
        let a = group("A".to_owned());
        let b = group("B".to_owned(), ResultPath::root_path()::segment("hero".to_owned()));
        let shared = task(a, b, b.path);
        let failure = task(b);
        let graph = WorkGraph::new(work(shared, failure));
        let completed = result("shared".to_owned());
        let errors = vec![error("failed".to_owned())];
        graph.mark_initial_groups_pending();
        graph.claim_tasks();
        graph.complete_tasks(vec![todo!("translate BinaryExpression at Kotlin line 310"), todo!("translate BinaryExpression at Kotlin line 310")]);
        graph.process_pending_groups().should_contain_exactly(WorkEvent::GroupFailure::new(b, errors), values(a, shared, completed), WorkEvent::GroupSuccess::new(a, vec![]), WorkEvent::terminated);
    }

    pub fn group_failures_combine_distinct_errors_from_the_completion_batch(&self) {
        let group = group("A".to_owned());
        let first = task(group);
        let second = task(group);
        let graph = WorkGraph::new(work(first, second));
        let first_error = error("first".to_owned());
        let second_error = error("second".to_owned());
        graph.mark_initial_groups_pending();
        graph.claim_tasks();
        graph.complete_tasks(vec![todo!("translate BinaryExpression at Kotlin line 333"), todo!("translate BinaryExpression at Kotlin line 334")]);
        graph.process_pending_groups().should_contain_exactly(WorkEvent::GroupFailure::new(group, vec![first_error, second_error]), WorkEvent::terminated);
        graph.mark_initial_groups_pending().should_be_empty();
    }

    pub fn tasks_without_delivery_groups_are_rejected(&self) {
        let task = todo!("translate CallExpression at Kotlin line 344");
        todo!("translate CallExpression at Kotlin line 346");
    }

    pub fn unregistered_tasks_cannot_complete(&self) {
        let graph = WorkGraph::new(Work::empty);
        let task = task(group("A".to_owned()));
        todo!("translate CallExpression at Kotlin line 354");
    }

    pub fn unclaimed_tasks_cannot_complete(&self) {
        let task = task(group("A".to_owned()));
        let graph = WorkGraph::new(work(task));
        graph.mark_initial_groups_pending();
        todo!("translate CallExpression at Kotlin line 363");
    }

    pub fn succeeded_groups_reject_new_tasks(&self) {
        let group = group("A".to_owned());
        let initial = task(group);
        let other = task(group("B".to_owned()));
        let graph = WorkGraph::new(work(initial, other));
        let initial_result = result("initial".to_owned());
        graph.mark_initial_groups_pending();
        graph.claim_tasks();
        graph.complete_tasks(vec![todo!("translate BinaryExpression at Kotlin line 375")]);
        graph.process_pending_groups().should_contain_exactly(values(group, initial, initial_result), WorkEvent::GroupSuccess::new(group, vec![]));
        graph.mark_initial_groups_pending().should_be_empty();
        todo!("translate CallExpression at Kotlin line 379");
    }

    fn group(&self, label: String, parent: Option<DeferDeliveryGroup>, path: ResultPath) -> Inferred { DeferDeliveryGroup::new(path, label, parent) }

    fn task(&self, groups: DeferDeliveryGroup, path: ResultPath) -> Inferred { todo!("translate CallExpression at Kotlin line 393") }

    fn work(&self, tasks: ExecutionGroupTask) -> Inferred { Work::new(tasks.todo!("translate CallExpression at Kotlin line 395").to_set(), tasks.to_list()) }

    fn result(&self, field: String, work: Work) -> Inferred { ExecutionGroupResult::new(map_of(todo!("translate BinaryExpression at Kotlin line 400")), vec![], work) }

    fn values(&self, group: DeferDeliveryGroup, task: ExecutionGroupTask, result: ExecutionGroupResult) -> Inferred { WorkEvent::GroupValues::new(group, vec![GroupValue::new(task.path, check_not_null(result.data), result.errors)]) }

    fn error(&self, message: String) -> GraphQLError { GraphQLError::new_error()::message(message)::build() }
}
