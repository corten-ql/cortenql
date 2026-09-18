// Draft only. Source core/tenant/api/src/main/kotlin/viaduct/api/globalid/GlobalID.kt
use std::collections::{HashMap, HashSet};
use crate::type_::Type;
use crate::node_object::NodeCompositeOutput;
use crate::node_object::NodeObject;
use vd_shared_apiannotations::stable_api::StableApi;

// Kotlin line 9
#[derive(Debug, Clone, PartialEq)]
pub struct GlobalID<T> {
    pub type_: Type<T>,
    pub internal_id: String,
}

impl<T> GlobalID<T> {
    pub fn new(type_: Type<T>, internal_id: String) -> Self {
        Self { type_, internal_id }
    }
}
