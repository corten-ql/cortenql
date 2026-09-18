// Draft only. Source core/engine/runtime/src/main/kotlin/viaduct/engine/runtime/execution/WorkGraph.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 3
pub struct WorkGraph {
    pub work: Work,
    group_states: Inferred,
    task_states: Inferred,
    roots: Inferred,
}

impl WorkGraph {
    pub fn new(work: Work) -> Self {
        Self { work, group_states: HashMap::new(), task_states: HashMap::new(), roots: HashSet::new() }
    }

    fn add_all(&self, work: Work) {
        todo!("translate ForExpression at Kotlin line 130");
        todo!("translate ForExpression at Kotlin line 133");
    }

    fn add_group(&self, group: DeferDeliveryGroup) -> GroupState {
        todo!("translate SafeQualifiedExpression at Kotlin line 150");
        let state = GroupState::new(group);
        self.group_states[group] = state;
        let parent = group.parent;
        if parent == None {
            self.roots.add(state);
        } else {
            add_group(parent).children.add(state);
        };
        return state;
    }

    pub fn complete_tasks(&self, task_completions: Vec<(ExecutionGroupTask, ExecutionGroupResult)>) {
        let newly_completed = todo!("translate CallExpression at Kotlin line 169");
        todo!("translate ForExpression at Kotlin line 178");
    }

    fn is_blocked_by_failure(&self, state: GroupState) -> bool {
        let mut current: Option<GroupState> = state;
        todo!("translate WhileExpression at Kotlin line 189");
        return false;
    }

    pub fn can_discard(&self, task: ExecutionGroupTask) -> bool { task.deferred_fragments.todo!("translate CallExpression at Kotlin line 201") }

    fn mark_groups_pending(&self, candidates: Vec<GroupState>) -> Vec<DeferDeliveryGroup> { todo!("translate CallExpression at Kotlin line 208") }

    pub fn mark_initial_groups_pending(&self) -> Vec<DeferDeliveryGroup> { mark_groups_pending(self.roots) }

    pub fn claim_tasks(&self) -> Vec<ExecutionGroupTask> { todo!("translate CallExpression at Kotlin line 232") }

    pub fn process_pending_groups(&self) -> Vec<WorkEvent> { todo!("translate CallExpression at Kotlin line 246") }

    pub fn has_pending_groups(&self) -> bool { self.group_states.values.todo!("translate CallExpression at Kotlin line 307") }
}

pub trait WorkGraph_TaskStatus {

}

#[derive(Debug, Clone, PartialEq)]
pub struct WorkGraph_TaskStatus_Unclaimed {

}

impl WorkGraph_TaskStatus_Unclaimed {
    pub fn new() -> Self {
        Self {  }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct WorkGraph_TaskStatus_Claimed {

}

impl WorkGraph_TaskStatus_Claimed {
    pub fn new() -> Self {
        Self {  }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct WorkGraph_TaskStatus_Completed {
    pub result: ExecutionGroupResult,
}

impl WorkGraph_TaskStatus_Completed {
    pub fn new(result: ExecutionGroupResult) -> Self {
        Self { result }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct WorkGraph_TaskStatus_Delivered {
    pub result: ExecutionGroupResult,
}

impl WorkGraph_TaskStatus_Delivered {
    pub fn new(result: ExecutionGroupResult) -> Self {
        Self { result }
    }
}

pub struct WorkGraph_TaskState {
    pub task: ExecutionGroupTask,
    pub status: TaskStatus,
    pub result: Option<ExecutionGroupResult>,
}

impl WorkGraph_TaskState {
    pub fn new(task: ExecutionGroupTask) -> Self {
        Self { task, status: TaskStatus::unclaimed, result: todo!("derive property at Kotlin line 48") }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WorkGraph_GroupStatus {
    Waiting,
    Pending,
    Succeeded,
    Failed,
    Skipped
}

pub struct WorkGraph_GroupState {
    pub group: DeferDeliveryGroup,
    pub tasks: Inferred,
    pub children: Inferred,
    pub status: Inferred,
}

impl WorkGraph_GroupState {
    pub fn new(group: DeferDeliveryGroup) -> Self {
        Self { group, tasks: HashSet::new(), children: HashSet::new(), status: GroupStatus::waiting }
    }
}
