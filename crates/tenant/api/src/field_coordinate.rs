// Draft only. Source core/tenant/api/src/main/kotlin/viaduct/api/select/FieldCoordinate.kt
use std::collections::{HashMap, HashSet};
use vd_shared_apiannotations::experimental_api::ExperimentalApi;

// Kotlin line 5
#[derive(Debug, Clone, PartialEq)]
pub struct FieldCoordinate {
    pub type_name: String,
    pub field_name: String,
}

impl FieldCoordinate {
    pub fn new(type_name: String, field_name: String) -> Self {
        Self { type_name, field_name }
    }
}
