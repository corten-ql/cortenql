// Draft only. Source core/engine/api/src/main/kotlin/viaduct/engine/api/spi/TenantModuleException.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 3
pub struct TenantModuleException {
    pub message: String,
    pub cause: Option<KotlinError>,
}

impl TenantModuleException {
    pub fn new(message: String, cause: Option<KotlinError>) -> Self {
        Self { message, cause }
    }
}
