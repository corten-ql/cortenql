// Draft only. Source core/tenant/api/src/main/kotlin/viaduct/api/documents/MutationFromAnnotation.kt
use std::collections::{HashMap, HashSet};
use vd_shared_apiannotations::stable_api::StableApi;

// Kotlin line 5
pub struct MutationFromAnnotation {
    pub operation_text: String,
}

impl MutationFromAnnotation {
    pub fn new() -> Self {
        Self { operation_text: todo!("derive property at Kotlin line 25") }
    }
}
