// Draft only. Source core/tenant/api/src/main/kotlin/viaduct/api/context/NodeExecutionContext.kt
use std::collections::{HashMap, HashSet};
use crate::global_id::GlobalID;
use crate::selection_set::SelectionSet;
use crate::node_object::NodeObject;
use crate::query::Query;
use vd_shared_apiannotations::stable_api::StableApi;

// Kotlin line 9
pub trait NodeExecutionContext<R> {
    fn id(&self) -> GlobalID<R>;
}

// Kotlin line 26
pub trait SelectiveNodeExecutionContext<R> {
    fn selections(&self) -> SelectionSet<R>;
}
