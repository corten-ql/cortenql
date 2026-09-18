// Draft only. Source core/service/api/src/main/kotlin/viaduct/service/api/SchemaId.kt
use std::collections::{HashMap, HashSet};
use vd_shared_apiannotations::internal_api::InternalApi;
use vd_shared_apiannotations::stable_api::StableApi;

// Kotlin line 6
pub struct SchemaId {
    pub id: String,
}

impl SchemaId {
    pub fn new(id: String) -> Self {
        Self { id }
    }

    pub fn to_string(&self) -> String { format!("SchemaId(id='{}')", self.id) }
}

#[derive(Debug, Clone, PartialEq)]
pub struct SchemaId_Scoped {
    pub id: String,
    pub scope_ids: HashSet<String>,
}

impl SchemaId_Scoped {
    pub fn new(id: String, scope_ids: HashSet<String>) -> Self {
        Self { id, scope_ids }
    }
}

pub struct SchemaId_Base {

}

impl SchemaId_Base {
    pub fn new() -> Self {
        Self {  }
    }
}

pub struct SchemaId_None {

}

impl SchemaId_None {
    pub fn new() -> Self {
        Self {  }
    }
}
