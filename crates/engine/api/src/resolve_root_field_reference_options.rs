// Draft only. Source core/engine/api/src/main/kotlin/viaduct/engine/api/ResolveRootFieldReferenceOptions.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 3
#[derive(Debug, Clone, PartialEq)]
pub struct ResolveRootFieldReferenceOptions {
    pub attribution: ExecutionAttribution,
    pub caller: Option<Caller>,
}

impl ResolveRootFieldReferenceOptions {
    pub fn new(attribution: ExecutionAttribution, caller: Option<Caller>) -> Self {
        Self { attribution, caller }
    }
}

pub struct ResolveRootFieldReferenceOptions_Companion {
    pub default: Inferred,
}

impl ResolveRootFieldReferenceOptions_Companion {
    pub fn new() -> Self {
        Self { default: ResolveRootFieldReferenceOptions::new() }
    }
}
