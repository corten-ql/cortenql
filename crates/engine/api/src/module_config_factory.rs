// Draft only. Source core/engine/api/src/main/kotlin/viaduct/engine/api/bootstrap/executionregistry/ModuleConfigFactory.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 3
pub trait ModuleConfigFactory {
    fn module_config_source(&self) -> Option<ModuleConfigSource>;
}
