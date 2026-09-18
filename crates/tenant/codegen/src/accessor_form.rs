// Draft only. Source core/tenant/codegen/src/main/kotlin/viaduct/tenant/codegen/bytecode/config/AccessorForm.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 3
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AccessorForm {
    STRICT,
    SOFT
}

impl AccessorForm {
    pub fn method_name(&self, field_accessor_name: String) -> String { field_accessor_name + self.suffix }
}
