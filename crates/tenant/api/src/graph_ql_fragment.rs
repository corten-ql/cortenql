// Draft only. Source core/tenant/api/src/main/kotlin/viaduct/api/documents/GraphQLFragment.kt
use std::collections::{HashMap, HashSet};
use vd_shared_apiannotations::experimental_api::ExperimentalApi;

// Kotlin line 6
pub struct GraphQLFragment {
    pub value: String,
}

impl GraphQLFragment {
    pub fn new(value: String) -> Self {
        Self { value }
    }
}
