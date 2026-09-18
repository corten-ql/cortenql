// Draft only. Source core/service/api/src/main/kotlin/viaduct/service/api/ExecutionResult.kt
use std::collections::{HashMap, HashSet};
use vd_shared_apiannotations::experimental_api::ExperimentalApi;
use vd_shared_apiannotations::stable_api::StableApi;

// Kotlin line 6
pub trait ExecutionResult {
    fn to_specification(&self) -> HashMap<String, Option<KotlinAny>>;
}

pub trait ExecutionResult_Standard {
    fn errors(&self) -> Vec<GraphQLError>;
    fn is_data_present(&self) -> bool;
    fn extensions(&self) -> Option<HashMap<KotlinAny, Option<KotlinAny>>>;
    fn get_data(&self) -> Option<HashMap<String, Option<KotlinAny>>>;
}

pub trait ExecutionResult_Initial {
    fn errors(&self) -> Vec<GraphQLError>;
    fn extensions(&self) -> Option<HashMap<KotlinAny, Option<KotlinAny>>>;
    fn has_next(&self) -> bool;
    fn pending(&self) -> Vec<PendingEntry>;
    fn get_data(&self) -> Option<HashMap<String, Option<KotlinAny>>>;
}

pub trait ExecutionResult_Update {
    fn has_next(&self) -> bool;
    fn incremental(&self) -> Vec<IncrementalEntry>;
    fn completed(&self) -> Vec<CompletedEntry>;
    fn pending(&self) -> Vec<PendingEntry>;
}

// Kotlin line 132
pub trait PendingEntry {
    fn id(&self) -> String;
    fn path(&self) -> Vec<KotlinAny>;
    fn label(&self) -> Option<String>;
    fn to_specification(&self) -> HashMap<String, Option<KotlinAny>>;
}

// Kotlin line 148
pub trait IncrementalEntry {
    fn id(&self) -> String;
    fn errors(&self) -> Vec<GraphQLError>;
    fn to_specification(&self) -> HashMap<String, Option<KotlinAny>>;
}

pub trait IncrementalEntry_Object {
    fn data(&self) -> HashMap<String, Option<KotlinAny>>;
    fn sub_path(&self) -> Option<Vec<KotlinAny>>;
}

// Kotlin line 170
pub trait CompletedEntry {
    fn id(&self) -> String;
    fn errors(&self) -> Vec<GraphQLError>;
    fn to_specification(&self) -> HashMap<String, Option<KotlinAny>>;
}
