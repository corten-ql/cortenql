//! Keeps track of which tasks belong to each deferred group, and when results can be delivered
//! (section 6.4.6 of the incremental delivery proposal).
use std::sync::Arc;

use apollo_compiler::collections::IndexMap;

use crate::api::graph_ql_error::GraphQLError;
use crate::api::result_path::ResultPath;
use crate::api::JsonMap;
use crate::runtime::execution::group::{ExecutionGroupResult, ExecutionGroupTask, Work};
use crate::runtime::incremental::defer::DeliveryGroup;

/// More fields of the object at this path.
#[derive(Debug, Clone, PartialEq)]
pub struct GroupValue {
    pub path: ResultPath,
    pub data: JsonMap,
    pub errors: Vec<GraphQLError>,
}

/// What happened, for the client to know.
#[derive(Debug, Clone, PartialEq)]
pub enum WorkEvent {
    /// The value is at the path of the group or below. It is delivered once, even if other groups
    /// need it.
    GroupValue(Arc<DeliveryGroup>, GroupValue),
    /// Everything in the group was delivered. Now the new groups can be, too.
    GroupSuccess { group: Arc<DeliveryGroup>, new_groups: Vec<Arc<DeliveryGroup>> },
    /// The group cannot be delivered.
    GroupFailure(Arc<DeliveryGroup>, Vec<GraphQLError>),
    /// Nothing is left. It can come together with other events.
    Terminated,
}

enum TaskStatus {
    Unclaimed,
    /// It may be running.
    Claimed,
    Completed(ExecutionGroupResult),
    /// With success.
    Delivered,
}
struct TaskState {
    task: Arc<ExecutionGroupTask>,
    status: TaskStatus,
}
impl TaskState {
    fn has_failed(&self) -> bool {
        matches!(&self.status, TaskStatus::Completed(result) if result.data.is_none())
    }
    fn has_succeeded(&self) -> bool {
        match &self.status {
            TaskStatus::Completed(result) => result.data.is_some(),
            TaskStatus::Delivered => true,
            TaskStatus::Unclaimed | TaskStatus::Claimed => false,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum GroupStatus {
    /// Usually for the group around it.
    Waiting,
    /// The client knows about it.
    Pending,
    Succeeded,
    /// The groups inside it are never delivered.
    Failed,
    /// There was nothing left to deliver, so the client does not know about it.
    Skipped,
}
struct GroupState {
    status: GroupStatus,
    parent: Option<usize>,
    children: Vec<usize>,
    tasks: Vec<TaskId>,
}

/// Identifies a task of a graph.
pub type TaskId = usize;

/// The caller runs the tasks and handles the events. A panic is a mistake of the caller.
#[derive(Default)]
pub struct WorkGraph {
    groups: IndexMap<Arc<DeliveryGroup>, GroupState>,
    tasks: Vec<TaskState>,
    /// Groups that are not inside another one.
    roots: Vec<usize>,
}

impl WorkGraph {
    pub fn new(work: Work) -> Self {
        let mut graph = Self::default();
        graph.add(work);
        graph
    }

    fn add(&mut self, work: Work) {
        for task in work {
            assert!(!task.groups.is_empty(), "Deferred tasks must participate in a group");
            let id = self.tasks.len();
            for group in &task.groups {
                let index = self.add_group(group);
                let status = self.groups[index].status;
                let can_add = matches!(status, GroupStatus::Waiting | GroupStatus::Pending) || self.is_blocked(index);
                assert!(can_add, "Cannot add work to a succeeded or skipped group");
                self.groups[index].tasks.push(id);
            }
            self.tasks.push(TaskState { task, status: TaskStatus::Unclaimed });
        }
    }
    fn add_group(&mut self, group: &Arc<DeliveryGroup>) -> usize {
        if let Some(index) = self.groups.get_index_of(group) {
            return index;
        }
        let parent = group.parent.as_ref().map(|parent| self.add_group(parent));
        let state = GroupState { status: GroupStatus::Waiting, parent, children: Vec::new(), tasks: Vec::new() };
        let (index, _) = self.groups.insert_full(group.clone(), state);
        match parent {
            Some(parent) => self.groups[parent].children.push(index),
            None => self.roots.push(index),
        }
        index
    }
    fn group(&self, index: usize) -> Arc<DeliveryGroup> {
        self.groups.get_index(index).expect("groups are never removed").0.clone()
    }
    fn index_of(&self, group: &Arc<DeliveryGroup>) -> usize {
        self.groups.get_index_of(group).expect("the groups of a task are added with it")
    }

    /// Whether the group or one around it has failed.
    fn is_blocked(&self, group: usize) -> bool {
        let mut groups = std::iter::successors(Some(group), |group| self.groups[*group].parent);
        groups.any(|group| self.groups[group].status == GroupStatus::Failed)
    }
    fn is_pending(&self, group: usize) -> bool {
        self.groups[group].status == GroupStatus::Pending && !self.is_blocked(group)
    }
    /// Whether the client still waits for a group.
    pub fn has_pending_groups(&self) -> bool {
        (0..self.groups.len()).any(|group| self.is_pending(group))
    }
    /// Whether no group needs the result any more. This does not change back.
    pub fn can_discard(&self, task: TaskId) -> bool {
        self.tasks[task].task.groups.iter().all(|group| {
            let index = self.index_of(group);
            let is_open = matches!(self.groups[index].status, GroupStatus::Waiting | GroupStatus::Pending);
            !is_open || self.is_blocked(index)
        })
    }

    /// The groups that the client is told about first.
    pub fn mark_initial_groups_pending(&mut self) -> Vec<Arc<DeliveryGroup>> {
        self.mark_pending(&self.roots.clone())
    }
    /// The groups inside a group without anything to deliver take its place.
    fn mark_pending(&mut self, groups: &[usize]) -> Vec<Arc<DeliveryGroup>> {
        let mut new_groups = Vec::new();
        for &index in groups {
            if self.is_blocked(index) {
                continue;
            }
            if self.groups[index].status == GroupStatus::Waiting {
                let mut tasks = self.groups[index].tasks.iter();
                if tasks.any(|task| !matches!(self.tasks[*task].status, TaskStatus::Delivered)) {
                    self.groups[index].status = GroupStatus::Pending;
                    new_groups.push(self.group(index));
                    continue;
                }
                self.groups[index].status = GroupStatus::Skipped;
            }
            if self.groups[index].status == GroupStatus::Skipped {
                new_groups.extend(self.mark_pending(&self.groups[index].children.clone()));
            }
        }
        new_groups
    }

    /// The tasks to run now. Each is given once.
    pub fn claim_tasks(&mut self) -> Vec<(TaskId, Arc<ExecutionGroupTask>)> {
        let mut claimed = Vec::new();
        for group in 0..self.groups.len() {
            if !self.is_pending(group) {
                continue;
            }
            for &id in &self.groups[group].tasks {
                let state = &mut self.tasks[id];
                if matches!(state.status, TaskStatus::Unclaimed) {
                    state.status = TaskStatus::Claimed;
                    claimed.push((id, state.task.clone()));
                }
            }
        }
        claimed
    }

    /// Stores the results of claimed tasks, and adds the work that was found by them.
    pub fn complete_tasks(&mut self, results: Vec<(TaskId, ExecutionGroupResult)>) {
        let mut found = Vec::new();
        for (id, mut result) in results {
            let state = self.tasks.get_mut(id).expect("Cannot complete an unregistered task");
            assert!(matches!(state.status, TaskStatus::Claimed), "Cannot complete a task that is not claimed");
            let work = std::mem::take(&mut result.work);
            if result.data.is_some() {
                found.push((id, work));
            }
            state.status = TaskStatus::Completed(result);
        }
        for (id, work) in found {
            if !self.can_discard(id) {
                self.add(work);
            }
        }
    }

    /// Delivers the groups whose tasks are done.
    pub fn process_pending_groups(&mut self) -> Vec<WorkEvent> {
        let mut events = Vec::new();
        loop {
            let before = events.len();
            for step in [Self::fail, Self::deliver] {
                for group in 0..self.groups.len() {
                    if self.is_pending(group) {
                        step(self, group, &mut events);
                    }
                }
            }
            if events.len() == before {
                break;
            }
        }
        if !self.has_pending_groups() {
            events.push(WorkEvent::Terminated);
        }
        events
    }
    /// If one of the tasks has failed.
    fn fail(&mut self, group: usize, events: &mut Vec<WorkEvent>) {
        let mut errors: Vec<GraphQLError> = Vec::new();
        let mut has_failed = false;
        for &task in &self.groups[group].tasks {
            let TaskStatus::Completed(result) = &self.tasks[task].status else { continue };
            if result.data.is_none() {
                has_failed = true;
                for error in &result.errors {
                    if !errors.contains(error) {
                        errors.push(error.clone());
                    }
                }
            }
        }
        if has_failed {
            self.groups[group].status = GroupStatus::Failed;
            events.push(WorkEvent::GroupFailure(self.group(group), errors));
        }
    }
    /// If all of the tasks have succeeded.
    fn deliver(&mut self, group: usize, events: &mut Vec<WorkEvent>) {
        let tasks = self.groups[group].tasks.clone();
        if !tasks.iter().all(|task| self.tasks[*task].has_succeeded()) {
            return;
        }
        for task in tasks {
            if matches!(self.tasks[task].status, TaskStatus::Delivered) {
                continue;
            }
            let owner = self.owner(task);
            let state = &mut self.tasks[task];
            let status = std::mem::replace(&mut state.status, TaskStatus::Delivered);
            if let TaskStatus::Completed(ExecutionGroupResult { data: Some(data), errors, .. }) = status {
                let value = GroupValue { path: state.task.path.clone(), data, errors };
                events.push(WorkEvent::GroupValue(owner, value));
            }
        }
        self.groups[group].status = GroupStatus::Succeeded;
        let new_groups = self.mark_pending(&self.groups[group].children.clone());
        events.push(WorkEvent::GroupSuccess { group: self.group(group), new_groups });
    }
    /// The group that a result is delivered for. It is the one with the longest path, as the
    /// specification requires.
    fn owner(&self, task: TaskId) -> Arc<DeliveryGroup> {
        let can_deliver = |group: &&Arc<DeliveryGroup>| {
            let index = self.index_of(group);
            self.is_pending(index) && !self.groups[index].tasks.iter().any(|task| self.tasks[*task].has_failed())
        };
        let groups = self.tasks[task].task.groups.iter().filter(can_deliver);
        let length = |group: &Arc<DeliveryGroup>| group.path.to_vec().len();
        // The first of those that are equally long.
        let longest =
            groups.reduce(|longest, group| if length(group) > length(longest) { group } else { longest });
        longest.expect("the group that is being delivered").clone()
    }
}
