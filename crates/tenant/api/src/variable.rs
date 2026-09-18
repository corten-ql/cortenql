// Draft only. Source core/tenant/api/src/main/kotlin/viaduct/api/resolver/Variable.kt
use std::collections::{HashMap, HashSet};
use vd_shared_apiannotations::stable_api::StableApi;

// Kotlin line 5
pub struct Variable {
    pub name: String,
    pub from_object_field: String,
    pub from_query_field: String,
    pub from_argument: String,
}

impl Variable {
    pub fn new(name: String, from_object_field: String, from_query_field: String, from_argument: String) -> Self {
        Self { name, from_object_field, from_query_field, from_argument }
    }
}

pub struct Variable_Companion {
    pub unset_string_value: String,
}

impl Variable_Companion {
    pub fn new() -> Self {
        Self { unset_string_value: "XY!#* N0T S3T!".to_owned() }
    }
}
