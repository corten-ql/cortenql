// Draft only. Source core/tenant/api/src/main/kotlin/viaduct/api/internal/NodeReferenceGRTFactory.kt
use std::collections::{HashMap, HashSet};
use crate::global_id::GlobalID;
use crate::node_object::NodeObject;
use vd_shared_apiannotations::internal_api::InternalApi;

// Kotlin line 7
pub trait NodeReferenceGRTFactory {
    fn node_ref<T>(&self, id: GlobalID<T>, internal_context: InternalContext) -> T;
}
