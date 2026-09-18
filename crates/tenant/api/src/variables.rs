// Draft only. Source core/tenant/api/src/main/kotlin/viaduct/api/resolver/Variables.kt
use std::collections::{HashMap, HashSet};
use vd_shared_apiannotations::stable_api::StableApi;

// Kotlin line 5
pub struct Variables {
    pub types: String,
}

impl Variables {
    pub fn new(types: String) -> Self {
        Self { types }
    }
}
