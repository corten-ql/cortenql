// Draft only. Source core/engine/api/src/main/kotlin/viaduct/engine/api/CheckerMetadata.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 3
#[derive(Debug, Clone, PartialEq)]
pub struct CheckerMetadata {
    pub checker_name: String,
    pub type_name: String,
    pub field_name: Option<String>,
}

impl CheckerMetadata {
    pub fn new(checker_name: String, type_name: String, field_name: Option<String>) -> Self {
        Self { checker_name, type_name, field_name }
    }

    pub fn to_tag_string(&self) -> String { if self.field_name != None {
        format!("{}:{}.{}", self.checker_name, self.type_name, self.field_name);
    } else {
        format!("{}:{}", self.checker_name, self.type_name);
    } }
}
