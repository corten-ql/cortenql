// Draft only. Source core/engine/runtime/src/main/kotlin/viaduct/engine/runtime/DeferredLateResolvedVariable.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 6
pub struct DeferredLateResolvedVariable {
    pub variable_name: String,
}

impl DeferredLateResolvedVariable {
    pub fn new(variable_name: String) -> Self {
        Self { variable_name }
    }

    pub async fn resolve(&self) -> Option<KotlinAny> {
        return self.await_();
    }

    pub fn to_string(&self) -> String {
        return format!("DFPLateResolvedVariable(variable: {})", self.variable_name);
    }
}
