// Draft only. Source core/tenant/api/src/main/kotlin/viaduct/api/batch/Group.kt
use std::collections::{HashMap, HashSet};
use crate::node_execution_context::SelectiveNodeExecutionContext;
use crate::selection_set::SelectionSet;
use crate::node_object::NodeObject;
use vd_shared_apiannotations::experimental_api::ExperimentalApi;

// Kotlin line 8
pub trait Group<T, C, K> {
    fn contexts(&self) -> Vec<C>;
    fn key(&self) -> K;
    fn selections(&self) -> SelectionSet<T>;
}
