// Draft only. Source core/tenant/ksp/src/main/kotlin/viaduct/ksp/validation/ResolverVariableSpec.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 3
#[derive(Debug, Clone, PartialEq)]
pub struct ResolverVariableSpec {
    pub name: String,
    pub from_object_field: Option<String>,
    pub from_query_field: Option<String>,
    pub from_argument: Option<String>,
}

impl ResolverVariableSpec {
    pub fn new(name: String, from_object_field: Option<String>, from_query_field: Option<String>, from_argument: Option<String>) -> Self {
        Self { name, from_object_field, from_query_field, from_argument }
    }
}
