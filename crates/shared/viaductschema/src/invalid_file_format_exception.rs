// Draft only. Source core/shared/viaductschema/src/main/kotlin/viaduct/graphql/schema/binary/InvalidFileFormatException.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 3
pub struct InvalidFileFormatException {
    pub message: String,
}

impl InvalidFileFormatException {
    pub fn new(message: String) -> Self {
        Self { message }
    }
}
