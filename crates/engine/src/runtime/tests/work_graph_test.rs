// Ported from WorkGraphTest.kt
use std::sync::Arc;

use serde_json::json;

use super::map;
use crate::api::graphql_error::GraphQLError;
use crate::api::result_path::ResultPath;
use crate::runtime::execution::group::{ExecutionGroupResult, ExecutionGroupTask, Work};
use crate::runtime::incremental::defer::DeliveryGroup;
use crate::runtime::work_graph::{CompletedTask, TaskId, WorkEvent, WorkGraph};

pub(super) fn group(label: &str, parent: Option<&Arc<DeliveryGroup>>) -> Arc<DeliveryGroup> {
    group_at(label, parent, &[])
}
pub(super) fn group_at(label: &str, parent: Option<&Arc<DeliveryGroup>>, path: &[&str]) -> Arc<DeliveryGroup> {
    let path = path.iter().fold(ResultPath::root(), |path, key| path.segment(*key));
    Arc::new(DeliveryGroup { path, label: Some(label.into()), parent: parent.cloned() })
}
/// A task at the path of its first group.
fn task(groups: &[&Arc<DeliveryGroup>]) -> Arc<ExecutionGroupTask> {
    task_at(groups, groups[0])
}
fn task_at(groups: &[&Arc<DeliveryGroup>], place: &Arc<DeliveryGroup>) -> Arc<ExecutionGroupTask> {
    let groups = groups.iter().map(|group| (*group).clone()).collect();
    ExecutionGroupTask::new(groups, place.path.clone(), || async { panic!("The graph must not run tasks") })
}
pub(super) fn done(field: &str, work: Work) -> ExecutionGroupResult {
    ExecutionGroupResult::new(Some(map(json!({ field: true }))), vec![], work)
}
pub(super) fn failed(messages: &[&str]) -> ExecutionGroupResult {
    let errors = messages.iter().map(|message| GraphQLError::new(*message)).collect();
    ExecutionGroupResult::new(None, errors, vec![])
}

pub(super) fn labels(groups: &[Arc<DeliveryGroup>]) -> String {
    groups.iter().map(|group| group.label.as_deref().unwrap()).collect::<Vec<_>>().join(" ")
}
/// Like `a: x`, `a done, b pending`, `a failed: message` and `end`.
pub(super) fn describe(events: &[WorkEvent]) -> Vec<String> {
    let label = |group: &Arc<DeliveryGroup>| group.label.clone().unwrap();
    let describe = |event: &WorkEvent| match event {
        WorkEvent::GroupValue(group, value) => {
            format!("{}: {}", label(group), value.data.keys().cloned().collect::<Vec<_>>().join(" "))
        }
        WorkEvent::GroupSuccess { group, new_groups } if new_groups.is_empty() => format!("{} done", label(group)),
        WorkEvent::GroupSuccess { group, new_groups } => {
            format!("{} done, {} pending", label(group), labels(new_groups))
        }
        WorkEvent::GroupFailure(group, errors) => {
            let messages: Vec<_> = errors.iter().map(|error| &*error.message).collect();
            format!("{} failed: {}", label(group), messages.join(", "))
        }
        WorkEvent::Terminated => "end".into(),
    };
    events.iter().map(describe).collect()
}

fn claim(graph: &mut WorkGraph) -> Vec<TaskId> {
    graph.claim_tasks().into_iter().map(|claimed| claimed.id).collect()
}
/// A graph whose first groups are announced and whose first tasks are running.
fn started(work: Work) -> WorkGraph {
    let mut graph = WorkGraph::new(work);
    graph.mark_initial_groups_pending();
    graph.claim_tasks();
    graph
}
fn complete(graph: &mut WorkGraph, results: Vec<(TaskId, ExecutionGroupResult)>) {
    graph.complete_tasks(results.into_iter().map(|(id, result)| CompletedTask { id, result }).collect());
}
#[track_caller]
fn assert_after(graph: &mut WorkGraph, results: Vec<(TaskId, ExecutionGroupResult)>, events: &[&str]) {
    complete(graph, results);
    assert_eq!(events, describe(&graph.process_pending_groups()));
    assert_eq!(events.last() != Some(&"end"), graph.has_pending_groups());
}

#[test]
fn groups_without_anything_to_deliver() {
    let mut graph = WorkGraph::new(vec![]);
    assert!(graph.mark_initial_groups_pending().is_empty());
    assert_after(&mut graph, vec![], &["end"]);

    let parent = group("parent", None);
    let child = group("child", Some(&group("middle", Some(&parent))));
    let mut graph = WorkGraph::new(vec![task(&[&child])]);
    assert_eq!("child", labels(&graph.mark_initial_groups_pending()));
    assert!(graph.mark_initial_groups_pending().is_empty());
    assert_eq!([0], claim(&mut graph)[..]);

    // The child only needs what its parent delivers.
    let child = group("child", Some(&parent));
    let grandchild = group("grandchild", Some(&child));
    let mut graph = started(vec![task(&[&parent, &child]), task(&[&grandchild])]);
    assert_after(&mut graph, vec![(0, done("x", vec![]))], &["parent: x", "parent done, grandchild pending"]);
    assert!(graph.can_discard(0) && !graph.can_discard(1));
    assert_eq!([1], claim(&mut graph)[..]);
    assert_after(&mut graph, vec![(1, done("y", vec![]))], &["grandchild: y", "grandchild done", "end"]);
}

#[test]
fn groups_inside_others() {
    let parent = group("parent", None);
    let child = group("child", Some(&parent));
    let mut graph = WorkGraph::new(vec![task(&[&parent]), task(&[&child])]);
    assert_eq!("parent", labels(&graph.mark_initial_groups_pending()));
    assert!(!graph.can_discard(1));
    assert_eq!([0], claim(&mut graph)[..]);
    assert!(claim(&mut graph).is_empty());
    assert_after(&mut graph, vec![(0, done("x", vec![]))], &["parent: x", "parent done, child pending"]);
    assert_eq!([1], claim(&mut graph)[..]);

    // The child is found by the task of the parent.
    let mut graph = started(vec![task(&[&parent])]);
    let found = done("x", vec![task(&[&child])]);
    assert_after(&mut graph, vec![(0, found)], &["parent: x", "parent done, child pending"]);
    assert_eq!([1], claim(&mut graph)[..]);
}

#[test]
fn shared_results() {
    let (a, b) = (group("a", None), group_at("b", None, &["items"]));
    let mut graph = WorkGraph::new(vec![task_at(&[&a, &b], &b), task(&[&a])]);
    graph.mark_initial_groups_pending();
    assert_eq!([0, 1], claim(&mut graph)[..]);
    // With the group that has the longest path.
    assert_after(&mut graph, vec![(0, done("shared", vec![]))], &["b: shared", "b done"]);
    assert!(!graph.can_discard(0));
    assert_after(&mut graph, vec![(1, done("own", vec![]))], &["a: own", "a done", "end"]);
    assert!(graph.can_discard(0));

    // The first one if the paths are equally long.
    let mut graph = started(vec![task(&[&group("first", None), &group("second", None)])]);
    let events = ["first: x", "first done", "second done", "end"];
    assert_after(&mut graph, vec![(0, done("x", vec![]))], &events);
}

#[test]
fn work_that_is_found_later() {
    let group = group("a", None);
    let mut graph = started(vec![task(&[&group])]);
    assert_after(&mut graph, vec![(0, done("x", vec![task(&[&group])]))], &[]);
    assert_eq!([1], claim(&mut graph)[..]);
    assert_after(&mut graph, vec![(1, done("y", vec![]))], &["a: x", "a: y", "a done", "end"]);
}

#[test]
fn failures() {
    let (a, b) = (group("a", None), group("b", None));
    let child = group("child", Some(&a));
    let mut graph = started(vec![task(&[&a]), task(&[&a]), task(&[&a, &b]), task(&[&child])]);
    assert_after(&mut graph, vec![(0, failed(&["no"]))], &["a failed: no"]);
    assert!(graph.can_discard(1) && graph.can_discard(3) && !graph.can_discard(2));
    assert_eq!((vec![1], vec![]), (graph.take_discarded(), graph.take_discarded()));

    // Errors are reported once.
    let mut graph = started(vec![task(&[&a]), task(&[&a])]);
    let results = vec![(0, failed(&["one"])), (1, failed(&["one", "two"]))];
    assert_after(&mut graph, results, &["a failed: one, two", "end"]);
    assert!(graph.mark_initial_groups_pending().is_empty());

    // A group that fails at the same moment does not get the shared value.
    let below = group_at("below", None, &["hero"]);
    let mut graph = started(vec![task_at(&[&a, &below], &below), task(&[&below])]);
    let results = vec![(0, done("shared", vec![])), (1, failed(&["no"]))];
    assert_after(&mut graph, results, &["below failed: no", "a: shared", "a done", "end"]);
}

/// A list with a `@defer` has a group for each item, and they can all finish at another moment.
#[test]
fn a_step_does_not_go_through_all_groups() {
    const GROUPS: usize = 30_000;
    let groups: Vec<_> = (0..GROUPS).map(|_| group("a", None)).collect();
    let mut graph = started(groups.iter().map(|group| task(&[group])).collect());
    let start = std::time::Instant::now();
    for id in 0..GROUPS - 1 {
        assert!(claim(&mut graph).is_empty());
        assert_after(&mut graph, vec![(id, done("x", vec![]))], &["a: x", "a done"]);
    }
    assert!(start.elapsed() < std::time::Duration::from_secs(10), "{:?}", start.elapsed());
}

#[test]
fn work_found_after_a_failure() {
    let (a, b) = (group("a", None), group("b", None));
    let (below_a, below_b) = (group("below a", Some(&a)), group("below b", Some(&b)));
    let mut graph = started(vec![task(&[&a]), task(&[&a, &b])]);
    assert_after(&mut graph, vec![(0, failed(&["no"]))], &["a failed: no"]);
    let found = vec![task(&[&a, &b]), task(&[&below_a]), task(&[&below_b])];
    assert_after(&mut graph, vec![(1, done("shared", found))], &[]);
    assert!(graph.can_discard(3) && !graph.can_discard(2));
    assert_eq!([2], claim(&mut graph)[..]);
    let events = ["b: shared", "b: more", "b done, below b pending"];
    assert_after(&mut graph, vec![(2, done("more", vec![]))], &events);
    assert_eq!([4], claim(&mut graph)[..]);
    assert_after(&mut graph, vec![(4, done("x", vec![]))], &["below b: x", "below b done", "end"]);
    assert!(graph.can_discard(3));

    // What a task found that nobody needs is ignored.
    let mut graph = started(vec![task(&[&a]), task(&[&a]), task(&[&b])]);
    assert_after(&mut graph, vec![(0, failed(&["no"]))], &["a failed: no"]);
    assert_after(&mut graph, vec![(1, done("late", vec![task(&[&b])]))], &[]);
    assert!(claim(&mut graph).is_empty());
    assert_after(&mut graph, vec![(2, done("x", vec![]))], &["b: x", "b done", "end"]);
}

#[test]
#[should_panic(expected = "must participate in a group")]
fn tasks_have_groups() {
    let place = ResultPath::root();
    WorkGraph::new(vec![ExecutionGroupTask::new(Default::default(), place, || async { unreachable!() })]);
}
#[test]
#[should_panic(expected = "not claimed")]
fn tasks_complete_once() {
    let mut graph = started(vec![task(&[&group("a", None)])]);
    complete(&mut graph, vec![(0, done("x", vec![])), (0, done("y", vec![]))]);
}
#[test]
#[should_panic(expected = "not claimed")]
fn tasks_are_claimed_first() {
    complete(&mut WorkGraph::new(vec![task(&[&group("a", None)])]), vec![(0, done("x", vec![]))]);
}
#[test]
#[should_panic(expected = "succeeded or skipped")]
fn groups_that_are_done_get_no_tasks() {
    let (a, b) = (group("a", None), group("b", None));
    let mut graph = started(vec![task(&[&a]), task(&[&b])]);
    assert_after(&mut graph, vec![(0, done("x", vec![]))], &["a: x", "a done"]);
    complete(&mut graph, vec![(1, done("y", vec![task(&[&a])]))]);
}
