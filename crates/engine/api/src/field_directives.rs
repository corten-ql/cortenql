// Draft only. Source core/engine/api/src/main/kotlin/viaduct/engine/api/FieldDirectives.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 3
pub trait FieldDirectives {
    fn has_directive(&self, name: String, args: Box<dyn Fn(Inferred) -> Option<Inferred>>) -> bool;
}
