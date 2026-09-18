// Draft only. Source core/engine/runtime/src/main/kotlin/viaduct/engine/runtime/RequestScopeCancellationException.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 5
pub struct RequestScopeCancellationException {
    pub message: String,
    pub cause: Option<KotlinError>,
}

impl RequestScopeCancellationException {
    pub fn new(message: String, cause: Option<KotlinError>) -> Self {
        Self { message, cause }
    }
}
