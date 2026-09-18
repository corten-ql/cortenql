// Draft only. Source core/tenant/api/src/main/kotlin/viaduct/api/documents/GraphQLOperation.kt
use std::collections::{HashMap, HashSet};
use vd_shared_apiannotations::stable_api::StableApi;

// Kotlin line 6
pub struct GraphQLOperation {
    pub value: String,
}

impl GraphQLOperation {
    pub fn new(value: String) -> Self {
        Self { value }
    }
}
