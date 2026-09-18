// Draft only. Source core/tenant/api/src/main/kotlin/viaduct/api/exception/ValueMapperException.kt
use std::collections::{HashMap, HashSet};
use vd_shared_apiannotations::stable_api::StableApi;

// Kotlin line 5
pub struct ValueMapperException {
    pub message: String,
    pub cause: Option<KotlinError>,
}

impl ValueMapperException {
    pub fn new(message: String, cause: Option<KotlinError>) -> Self {
        Self { message, cause }
    }
}
