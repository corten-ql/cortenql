// Draft only. Source core/engine/api/src/main/kotlin/viaduct/engine/api/ParentManagedValue.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 3
pub struct ParentManagedValue {
    pub value: Option<KotlinAny>,
}

impl ParentManagedValue {
    pub fn new(value: Option<KotlinAny>) -> Self {
        Self { value }
    }
}
