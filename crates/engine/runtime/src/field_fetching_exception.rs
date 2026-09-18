// Draft only. Source core/engine/runtime/src/main/kotlin/viaduct/engine/runtime/exceptions/FieldFetchingException.kt
use std::collections::{HashMap, HashSet};
use vd_shared_errors::exceptions::PassthroughException;

// Kotlin line 9
pub struct FieldFetchingException {
    pub path: ResultPath,
    pub location: SourceLocation,
    pub cause: Option<KotlinError>,
}

impl FieldFetchingException {
    pub fn new(path: ResultPath, location: SourceLocation, cause: Option<KotlinError>) -> Self {
        Self { path, location, cause }
    }

    pub fn to_graph_ql_error(&self) -> GraphQLError {
        return GraphQLError::new_error()::message(todo!("translate SafeQualifiedExpression at Kotlin line 26"))::error_type(ErrorClassification::error_classification("VIADUCT_FIELD_FETCHING_EXCEPTION".to_owned()))::path(self.path)::location(self.location)::build();
    }
}

pub struct FieldFetchingException_Companion {

}

impl FieldFetchingException_Companion {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn wrap_with_path_and_location(&self, cause: KotlinError, path: ResultPath, location: SourceLocation) -> Inferred { FieldFetchingException::new(path, location, cause) }
}
