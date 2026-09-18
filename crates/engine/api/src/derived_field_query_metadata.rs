// Draft only. Source core/engine/api/src/main/kotlin/viaduct/engine/api/derived/DerivedFieldQueryMetadata.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 3
#[derive(Debug, Clone, PartialEq)]
pub struct DerivedFieldQueryMetadata {
    pub query_name: String,
    pub root_field_name: String,
    pub class_path: String,
    pub provider_short_classpath: String,
    pub on_root_query: bool,
    pub on_root_mutation: bool,
    pub allow_mutation_on_query: bool,
    pub field_owning_tenant: Option<String>,
    pub force_engine_resolution: bool,
}

impl DerivedFieldQueryMetadata {
    pub fn new(query_name: String, root_field_name: String, class_path: String, provider_short_classpath: String, on_root_query: bool, on_root_mutation: bool, allow_mutation_on_query: bool, field_owning_tenant: Option<String>, force_engine_resolution: bool) -> Self {
        Self { query_name, root_field_name, class_path, provider_short_classpath, on_root_query, on_root_mutation, allow_mutation_on_query, field_owning_tenant, force_engine_resolution }
    }
}
