// Draft only. Source core/engine/runtime/src/main/kotlin/viaduct/engine/runtime/execution/ExecutionMode.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 3
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExecutionMode {
    Normal,
    Serial
}
