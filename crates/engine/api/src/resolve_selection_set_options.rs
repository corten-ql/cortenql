// Draft only. Source core/engine/api/src/main/kotlin/viaduct/engine/api/ResolveSelectionSetOptions.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 3
#[derive(Debug, Clone, PartialEq)]
pub struct ResolveSelectionSetOptions {
    pub operation_type: OperationType,
    pub attribution: ExecutionAttribution,
}

impl ResolveSelectionSetOptions {
    pub fn new(operation_type: OperationType, attribution: ExecutionAttribution) -> Self {
        Self { operation_type, attribution }
    }
}

pub struct ResolveSelectionSetOptions_Companion {
    pub default: Inferred,
    pub mutation: Inferred,
}

impl ResolveSelectionSetOptions_Companion {
    pub fn new() -> Self {
        Self { default: ResolveSelectionSetOptions::new(), mutation: ResolveSelectionSetOptions::new(Engine::operation_type::mutation) }
    }
}
