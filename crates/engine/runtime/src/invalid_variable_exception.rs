// Draft only. Source core/engine/runtime/src/main/kotlin/viaduct/engine/runtime/tenantloading/InvalidVariableException.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 3
pub struct InvalidVariableException {
    pub type_or_field_coordinate: TypeOrFieldCoordinate,
    pub variable_name: String,
    pub reason: String,
    pub message: String,
}

impl InvalidVariableException {
    pub fn new(type_or_field_coordinate: TypeOrFieldCoordinate, variable_name: String, reason: String) -> Self {
        Self { type_or_field_coordinate, variable_name, reason, message: todo!("derive property at Kotlin line 8") }
    }
}
