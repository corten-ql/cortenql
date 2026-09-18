// Draft only. Source core/engine/api/src/main/kotlin/viaduct/engine/api/StandardResolutionValue.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 3
pub struct StandardResolutionValue {
    pub value: Option<KotlinAny>,
}

impl StandardResolutionValue {
    pub fn new(value: Option<KotlinAny>) -> Self {
        Self { value }
    }
}
