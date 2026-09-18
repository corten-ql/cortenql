// Draft only. Source core/engine/runtime/src/main/kotlin/viaduct/engine/runtime/observability/ResolverOutputContext.kt
use std::collections::{HashMap, HashSet};
use vd_service_api::error_reporter::ErrorReporter;

// Kotlin line 5
#[derive(Debug, Clone, PartialEq)]
pub struct ResolverOutputContext {
    pub error_reporter: ErrorReporter,
    pub missing_field_errors_enabled: bool,
}

impl ResolverOutputContext {
    pub fn new(error_reporter: ErrorReporter, missing_field_errors_enabled: bool) -> Self {
        Self { error_reporter, missing_field_errors_enabled }
    }
}

// Kotlin line 17
pub struct ResolverOutputMissingFieldException {
    pub object_type: String,
    pub field_name: String,
}

impl ResolverOutputMissingFieldException {
    pub fn new(object_type: String, field_name: String) -> Self {
        Self { object_type, field_name }
    }
}

pub struct ResolverOutputMissingFieldException_Companion {
    pub graphql_error_code: String,
}

impl ResolverOutputMissingFieldException_Companion {
    pub fn new() -> Self {
        Self { graphql_error_code: "VIADUCT_RESOLVER_OUTPUT_MISSING_FIELD".to_owned() }
    }
}
