// Draft only. Source core/engine/runtime/src/main/kotlin/viaduct/engine/runtime/LateResolvedVariable.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 3
pub trait LateResolvedVariable {
    async fn resolve(&self) -> Option<KotlinAny>;
}
