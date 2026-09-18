// Draft only. Source core/engine/api/src/main/kotlin/viaduct/engine/api/ResolutionPolicy.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 3
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ResolutionPolicy {
    STANDARD,
    PARENT_MANAGED
}
