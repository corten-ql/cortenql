// Draft only. Source core/engine/api/src/main/kotlin/viaduct/engine/api/TenantModuleMetadata.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 3
#[derive(Debug, Clone, PartialEq)]
pub struct TenantModuleMetadata {
    pub name: Option<String>,
}

impl TenantModuleMetadata {
    pub fn new(name: Option<String>) -> Self {
        Self { name }
    }
}

pub struct TenantModuleMetadata_Companion {
    pub empty: Inferred,
}

impl TenantModuleMetadata_Companion {
    pub fn new() -> Self {
        Self { empty: TenantModuleMetadata::new() }
    }

    pub fn from_map(&self, map: HashMap<String, String>) -> TenantModuleMetadata { TenantModuleMetadata::new(map["name".to_owned()]) }
}
