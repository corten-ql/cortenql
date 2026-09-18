// Draft only. Source core/engine/runtime/src/main/kotlin/viaduct/engine/runtime/execution/CompletionErrors.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 8
pub struct CompletionErrors {

}

impl CompletionErrors {
    pub fn new() -> Self {
        Self {  }
    }
}

pub struct CompletionErrors_NonNullableFieldWithErrorException {
    pub non_null_exception: NonNullableFieldWasNullException,
    pub underlying_exception: KotlinError,
}

impl CompletionErrors_NonNullableFieldWithErrorException {
    pub fn new(non_null_exception: NonNullableFieldWasNullException, underlying_exception: KotlinError) -> Self {
        Self { non_null_exception, underlying_exception }
    }
}

pub struct CompletionErrors_FieldCompletionException {
    pub graph_ql_errors: Vec<GraphQLError>,
    pub cause: Option<KotlinError>,
}

impl CompletionErrors_FieldCompletionException {
    pub fn new(graph_ql_errors: Vec<GraphQLError>, cause: Option<KotlinError>) -> Self {
        Self { graph_ql_errors, cause }
    }
}
