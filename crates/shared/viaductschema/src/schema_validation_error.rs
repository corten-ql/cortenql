// Draft only. Source core/shared/viaductschema/src/main/kotlin/viaduct/graphql/schema/validation/SchemaValidationError.kt
use std::collections::{HashMap, HashSet};
use crate::viaduct_schema::ViaductSchema;

// Kotlin line 5
#[derive(Debug, Clone, PartialEq)]
pub struct SchemaValidationError {
    pub code: String,
    pub message: String,
    pub location: SchemaLocation,
    pub severity: Severity,
}

impl SchemaValidationError {
    pub fn new(code: String, message: String, location: SchemaLocation, severity: Severity) -> Self {
        Self { code, message, location, severity }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SchemaValidationError_Severity {
    ERROR,
    WARNING
}

// Kotlin line 17
#[derive(Debug, Clone, PartialEq)]
pub struct SchemaLocation {
    pub path: Vec<String>,
    pub source_location: Option<SourceLocation>,
}

impl SchemaLocation {
    pub fn new(path: Vec<String>, source_location: Option<SourceLocation>) -> Self {
        Self { path, source_location }
    }

    pub fn to_string(&self) -> String {
        let file = todo!("translate SafeQualifiedExpression at Kotlin line 25").unwrap_or_else(|| "".to_owned());
        return file + self.path.join_to_string(".".to_owned());
    }

    pub fn with_source_location(&self, loc: Option<SourceLocation>) -> Inferred { copy(loc) }
}

pub struct SchemaLocation_Companion {

}

impl SchemaLocation_Companion {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn of_type(&self, type_name: String) -> Inferred { SchemaLocation::new(vec![type_name]) }

    pub fn of_field(&self, type_name: String, field_name: String) -> Inferred { SchemaLocation::new(vec![type_name, field_name]) }

    pub fn of_directive(&self, directive_name: String) -> Inferred { SchemaLocation::new(vec![format!("@{}", directive_name)]) }
}
