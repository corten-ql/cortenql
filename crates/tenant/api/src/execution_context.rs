// Draft only. Source core/tenant/api/src/main/kotlin/viaduct/api/context/ExecutionContext.kt
use std::collections::{HashMap, HashSet};
use crate::global_id::GlobalID;
use crate::type_::Type;
use crate::node_object::NodeObject;
use vd_shared_apiannotations::stable_api::StableApi;

// Kotlin line 8
pub trait ExecutionContext {
    fn request_context(&self) -> Option<KotlinAny>;
    fn global_id_for<T>(&self, type_: Type<T>, internal_id: String) -> GlobalID<T>;
}
