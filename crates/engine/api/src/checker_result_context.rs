// Draft only. Source core/engine/api/src/main/kotlin/viaduct/engine/api/CheckerResultContext.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 3
#[derive(Debug, Clone, PartialEq)]
pub struct CheckerResultContext {
    pub field_directives: Option<FieldDirectives>,
}

impl CheckerResultContext {
    pub fn new(field_directives: Option<FieldDirectives>) -> Self {
        Self { field_directives }
    }
}
