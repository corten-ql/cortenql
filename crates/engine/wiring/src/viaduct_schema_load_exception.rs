// Draft only. Source core/engine/wiring/src/main/kotlin/viaduct/engine/ViaductSchemaLoadException.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 3
pub struct ViaductSchemaLoadException {
    pub message: String,
    pub cause: Option<KotlinError>,
}

impl ViaductSchemaLoadException {
    pub fn new(message: String, cause: Option<KotlinError>) -> Self {
        Self { message, cause }
    }
}
