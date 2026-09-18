// Draft only. Source core/engine/runtime/src/main/kotlin/viaduct/engine/runtime/execution/Defer.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 8
#[derive(Debug, Clone, PartialEq)]
pub struct Defer {
    pub label: Option<String>,
    directive: Directive,
}

impl Defer {
    pub fn new(label: Option<String>, directive: Directive) -> Self {
        Self { label, directive }
    }
}

// Kotlin line 11
#[derive(Debug, Clone, PartialEq)]
pub struct DeferUsage {
    pub defer: Defer,
    pub parent: Option<DeferUsage>,
}

impl DeferUsage {
    pub fn new(defer: Defer, parent: Option<DeferUsage>) -> Self {
        Self { defer, parent }
    }
}

// Kotlin line 14
pub struct DeferDeliveryGroup {
    pub path: ResultPath,
    pub label: Option<String>,
    pub parent: Option<DeferDeliveryGroup>,
}

impl DeferDeliveryGroup {
    pub fn new(path: ResultPath, label: Option<String>, parent: Option<DeferDeliveryGroup>) -> Self {
        Self { path, label, parent }
    }
}

// Kotlin line 39
pub type DeferMap = HashMap<DeferUsage, DeferDeliveryGroup>;

// Kotlin line 46
pub struct ExecutionGroupTask {
    pub deferred_fragments: HashSet<DeferDeliveryGroup>,
    pub path: ResultPath,
    execute: Box<dyn Fn() -> ExecutionGroupResult>,
}

impl ExecutionGroupTask {
    pub fn new(deferred_fragments: HashSet<DeferDeliveryGroup>, path: ResultPath, execute: Box<dyn Fn() -> ExecutionGroupResult>) -> Self {
        Self { deferred_fragments, path, execute }
    }

    pub async fn run(&self) -> ExecutionGroupResult { execute() }
}

// Kotlin line 80
#[derive(Debug, Clone, PartialEq)]
pub struct ExecutionGroupResult {
    pub data: Option<HashMap<String, Option<KotlinAny>>>,
    pub errors: Vec<GraphQLError>,
    pub work: Work,
}

impl ExecutionGroupResult {
    pub fn new(data: Option<HashMap<String, Option<KotlinAny>>>, errors: Vec<GraphQLError>, work: Work) -> Self {
        Self { data, errors, work }
    }
}

// Kotlin line 94
pub fn to_execution_group_result(receiver: ExecutionResult, work: Work) -> ExecutionGroupResult {
    todo!("translate CallExpression at Kotlin line 95");
    let data = get_data();
    todo!("translate CallExpression at Kotlin line 97");
    todo!("translate AnnotatedExpression at Kotlin line 100");
}

// Kotlin line 104
#[derive(Debug, Clone, PartialEq)]
pub struct ExecutionPlanResult {
    pub data: HashMap<String, Option<KotlinAny>>,
    pub work: Work,
}

impl ExecutionPlanResult {
    pub fn new(data: HashMap<String, Option<KotlinAny>>, work: Work) -> Self {
        Self { data, work }
    }
}

pub struct ExecutionPlanResult_Companion {

}

impl ExecutionPlanResult_Companion {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn from_field_results(&self, fields: HashMap<String, FieldCompletionResult>) -> ExecutionPlanResult { ExecutionPlanResult::new(fields.todo!("translate CallExpression at Kotlin line 118"), fields.values.todo!("translate CallExpression at Kotlin line 119")) }
}

// Kotlin line 124
#[derive(Debug, Clone, PartialEq)]
pub struct Work {
    pub groups: HashSet<DeferDeliveryGroup>,
    pub tasks: Vec<ExecutionGroupTask>,
}

impl Work {
    pub fn new(groups: HashSet<DeferDeliveryGroup>, tasks: Vec<ExecutionGroupTask>) -> Self {
        Self { groups, tasks }
    }

    pub fn plus(&self, other: Work) -> Work { if other == empty {
        self;
    } else {
        copy(self.groups + other.groups, self.tasks + other.tasks);
    } }

    pub fn retain_for_data(&self, original_data: Option<HashMap<String, Option<KotlinAny>>>, data: Option<HashMap<String, Option<KotlinAny>>>, path: ResultPath) -> Work {
        if data == None { return empty };
        if self == empty { return self };
        let prefix = path.to_list();
        let missing = Any::new();
        todo!("translate NamedFunction at Kotlin line 171");
        todo!("translate NamedFunction at Kotlin line 181");
        let retained_groups = self.groups.todo!("translate CallExpression at Kotlin line 194");
        let retained_tasks = self.tasks.todo!("translate CallExpression at Kotlin line 195");
        return if retained_groups == self.groups && retained_tasks == self.tasks { self } else { Work::new(retained_groups, retained_tasks) };
    }
}

pub struct Work_Companion {
    pub empty: Work,
}

impl Work_Companion {
    pub fn new() -> Self {
        Self { empty: Work::new(HashSet::new(), vec![]) }
    }
}

// Kotlin line 213
#[derive(Debug, Clone, PartialEq)]
pub struct GroupValue {
    pub path: ResultPath,
    pub data: HashMap<String, Option<KotlinAny>>,
    pub errors: Vec<GraphQLError>,
}

impl GroupValue {
    pub fn new(path: ResultPath, data: HashMap<String, Option<KotlinAny>>, errors: Vec<GraphQLError>) -> Self {
        Self { path, data, errors }
    }
}

// Kotlin line 227
pub trait WorkEvent {

}

#[derive(Debug, Clone, PartialEq)]
pub struct WorkEvent_GroupValues {
    pub group: DeferDeliveryGroup,
    pub values: Vec<GroupValue>,
}

impl WorkEvent_GroupValues {
    pub fn new(group: DeferDeliveryGroup, values: Vec<GroupValue>) -> Self {
        Self { group, values }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct WorkEvent_GroupSuccess {
    pub group: DeferDeliveryGroup,
    pub new_groups: Vec<DeferDeliveryGroup>,
}

impl WorkEvent_GroupSuccess {
    pub fn new(group: DeferDeliveryGroup, new_groups: Vec<DeferDeliveryGroup>) -> Self {
        Self { group, new_groups }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct WorkEvent_GroupFailure {
    pub group: DeferDeliveryGroup,
    pub errors: Vec<GraphQLError>,
}

impl WorkEvent_GroupFailure {
    pub fn new(group: DeferDeliveryGroup, errors: Vec<GraphQLError>) -> Self {
        Self { group, errors }
    }
}

pub struct WorkEvent_Terminated {

}

impl WorkEvent_Terminated {
    pub fn new() -> Self {
        Self {  }
    }
}
