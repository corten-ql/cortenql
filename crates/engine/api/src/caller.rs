// Draft only. Source core/engine/api/src/main/kotlin/viaduct/engine/api/Caller.kt
use std::collections::{HashMap, HashSet};
use vd_shared_apiannotations::internal_api::InternalApi;

// Kotlin line 5
#[derive(Debug, Clone, PartialEq)]
pub struct Caller {
    pub tenant_name: Option<String>,
    pub type_name: String,
    pub field_name: Option<String>,
}

impl Caller {
    pub fn new(tenant_name: Option<String>, type_name: String, field_name: Option<String>) -> Self {
        Self { tenant_name, type_name, field_name }
    }
}
