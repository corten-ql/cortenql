// Draft only. Source core/tenant/api/src/main/kotlin/viaduct/api/internal/ResolverFor.kt
use std::collections::{HashMap, HashSet};
use vd_shared_apiannotations::internal_api::InternalApi;

// Kotlin line 5
pub struct ResolverFor {
    pub type_name: String,
    pub field_name: String,
    pub is_selective: bool,
    pub is_batching: bool,
}

impl ResolverFor {
    pub fn new(type_name: String, field_name: String, is_selective: bool, is_batching: bool) -> Self {
        Self { type_name, field_name, is_selective, is_batching }
    }
}
