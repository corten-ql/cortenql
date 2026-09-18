// Draft only. Source core/tenant/api/src/main/kotlin/viaduct/api/resolver/Resolver.kt
use std::collections::{HashMap, HashSet};
use vd_shared_apiannotations::stable_api::StableApi;

// Kotlin line 6
pub struct Resolver {
    pub object_value_fragment: String,
    pub query_value_fragment: String,
    pub variables: Vec<Variable>,
}

impl Resolver {
    pub fn new(object_value_fragment: String, query_value_fragment: String, variables: Vec<Variable>) -> Self {
        Self { object_value_fragment, query_value_fragment, variables }
    }
}
