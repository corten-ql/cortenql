// Draft only. Source core/shared/viaductschema/src/main/kotlin/viaduct/graphql/schema/InvalidSchemaException.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 3
pub struct InvalidSchemaException {
    pub message: String,
}

impl InvalidSchemaException {
    pub fn new(message: String) -> Self {
        Self { message }
    }
}
