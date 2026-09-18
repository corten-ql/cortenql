// Draft only. Source core/engine/runtime/src/main/kotlin/viaduct/engine/runtime/FieldRewriterMetadata.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 3
#[derive(Debug, Clone, PartialEq)]
pub struct FieldRewriterMetadata {
    pub prefix: String,
    pub class_path: String,
    pub late_resolved_variables: HashMap<String, LateResolvedVariable>,
}

impl FieldRewriterMetadata {
    pub fn new(prefix: String, class_path: String, late_resolved_variables: HashMap<String, LateResolvedVariable>) -> Self {
        Self { prefix, class_path, late_resolved_variables }
    }
}
