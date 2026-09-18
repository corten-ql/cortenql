// Draft only. Source core/engine/runtime/src/main/kotlin/viaduct/engine/runtime/execution/InternalEngineException.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 8
pub struct InternalEngineException {
    pub path: ResultPath,
    pub location: SourceLocation,
    pub cause: Option<KotlinError>,
}

impl InternalEngineException {
    pub fn new(path: ResultPath, location: SourceLocation, cause: Option<KotlinError>) -> Self {
        Self { path, location, cause }
    }

    pub fn to_graph_ql_error(&self) -> GraphQLError {
        return GraphQLError::new_error()::message(todo!("translate SafeQualifiedExpression at Kotlin line 30"))::error_type(ErrorClassification::error_classification("VIADUCT_INTERNAL_ENGINE_EXCEPTION".to_owned()))::path(self.path)::location(self.location)::build();
    }
}

pub struct InternalEngineException_Companion {

}

impl InternalEngineException_Companion {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn wrap_with_path_and_location(&self, cause: KotlinError, path: ResultPath, location: SourceLocation) -> Inferred { InternalEngineException::new(path, location, cause) }
}
