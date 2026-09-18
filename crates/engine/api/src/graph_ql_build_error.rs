// Draft only. Source core/engine/api/src/main/kotlin/viaduct/engine/api/GraphQLBuildError.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 3
pub struct GraphQLBuildError {
    pub message: String,
    pub cause: Option<KotlinError>,
}

impl GraphQLBuildError {
    pub fn new(message: String, cause: Option<KotlinError>) -> Self {
        Self { message, cause }
    }
}
