// Draft only. Source core/engine/api/src/main/kotlin/viaduct/engine/api/CompleteSelectionSetOptions.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 3
#[derive(Debug, Clone, PartialEq)]
pub struct CompleteSelectionSetOptions {
    pub bypass_access_checks: bool,
    pub is_field_type_plan: bool,
}

impl CompleteSelectionSetOptions {
    pub fn new(bypass_access_checks: bool, is_field_type_plan: bool) -> Self {
        Self { bypass_access_checks, is_field_type_plan }
    }
}

pub struct CompleteSelectionSetOptions_Companion {
    pub default: Inferred,
}

impl CompleteSelectionSetOptions_Companion {
    pub fn new() -> Self {
        Self { default: CompleteSelectionSetOptions::new() }
    }
}
