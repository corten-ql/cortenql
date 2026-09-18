// Draft only. Source core/engine/api/src/main/kotlin/viaduct/engine/api/IncrementalExecutionResult.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 9
pub trait IncrementalExecutionResult {
    fn pending(&self) -> Vec<PendingEntry>;
    fn has_next(&self) -> bool;
    fn updates(&self) -> Flow<Update>;
    fn cancel(&self);
    fn transform(&self, builder_consumer: Consumer<Builder<KotlinAny>>) -> IncrementalExecutionResult;
}

pub trait IncrementalExecutionResult_Update {
    fn has_next(&self) -> bool;
    fn incremental(&self) -> Vec<IncrementalEntry>;
    fn completed(&self) -> Vec<CompletedEntry>;
    fn pending(&self) -> Vec<PendingEntry>;
    fn to_specification(&self) -> HashMap<String, Option<KotlinAny>>;
}

// Kotlin line 41
pub struct PendingEntry {
    pub id: String,
    pub path: ResultPath,
    pub label: Option<String>,
}

impl PendingEntry {
    pub fn new(id: String, path: ResultPath, label: Option<String>) -> Self {
        Self { id, path, label }
    }

    pub fn to_specification(&self) -> HashMap<String, Option<KotlinAny>> { todo!("translate CallExpression at Kotlin line 44") }
}

// Kotlin line 51
pub trait IncrementalEntry {
    fn id(&self) -> String;
    fn errors(&self) -> Vec<GraphQLError>;
    fn to_specification(&self) -> HashMap<String, Option<KotlinAny>>;
}

pub struct IncrementalEntry_Object {
    pub id: String,
    pub data: HashMap<String, Option<KotlinAny>>,
    pub errors: Vec<GraphQLError>,
    pub sub_path: Option<ResultPath>,
}

impl IncrementalEntry_Object {
    pub fn new(id: String, data: HashMap<String, Option<KotlinAny>>, errors: Vec<GraphQLError>, sub_path: Option<ResultPath>) -> Self {
        Self { id, data, errors, sub_path }
    }

    pub fn to_specification(&self) -> HashMap<String, Option<KotlinAny>> { todo!("translate CallExpression at Kotlin line 66") }
}

// Kotlin line 75
pub struct CompletedEntry {
    pub id: String,
    pub errors: Vec<GraphQLError>,
}

impl CompletedEntry {
    pub fn new(id: String, errors: Vec<GraphQLError>) -> Self {
        Self { id, errors }
    }

    pub fn to_specification(&self) -> HashMap<String, Option<KotlinAny>> { todo!("translate CallExpression at Kotlin line 78") }
}
