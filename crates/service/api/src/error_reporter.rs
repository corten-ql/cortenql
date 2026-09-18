// Draft only. Source core/service/api/src/main/kotlin/viaduct/service/api/spi/ErrorReporter.kt
use std::collections::{HashMap, HashSet};
use vd_shared_apiannotations::stable_api::StableApi;
use vd_shared_graphql::source_location::SourceLocation;

// Kotlin line 6
pub trait ErrorReporter {
    fn report_resolver_error(&self, exception: KotlinError, error_message: String, metadata: Metadata);
}

#[derive(Debug, Clone, PartialEq)]
pub struct ErrorReporter_Metadata {
    pub field_name: Option<String>,
    pub parent_type: Option<String>,
    pub operation_name: Option<String>,
    pub is_framework_error: Option<bool>,
    pub resolvers: Option<Vec<String>>,
    pub execution_path: Option<Vec<KotlinAny>>,
    pub source_location: Option<SourceLocation>,
    pub request_context: Option<KotlinAny>,
    pub component_name: Option<String>,
    pub is_suboperation: bool,
}

impl ErrorReporter_Metadata {
    pub fn new(field_name: Option<String>, parent_type: Option<String>, operation_name: Option<String>, is_framework_error: Option<bool>, resolvers: Option<Vec<String>>, execution_path: Option<Vec<KotlinAny>>, source_location: Option<SourceLocation>, request_context: Option<KotlinAny>, component_name: Option<String>, is_suboperation: bool) -> Self {
        Self { field_name, parent_type, operation_name, is_framework_error, resolvers, execution_path, source_location, request_context, component_name, is_suboperation }
    }

    pub fn to_extensions(&self) -> HashMap<String, String> {
        let map = HashMap::new();
        todo!("translate SafeQualifiedExpression at Kotlin line 86");
        todo!("translate SafeQualifiedExpression at Kotlin line 87");
        todo!("translate SafeQualifiedExpression at Kotlin line 88");
        todo!("translate SafeQualifiedExpression at Kotlin line 89");
        todo!("translate SafeQualifiedExpression at Kotlin line 90");
        return map;
    }

    pub fn to_string(&self) -> String { list_of_not_null(self.field_name, self.parent_type, self.operation_name, self.is_framework_error, self.resolvers).join_to_string(", ".to_owned(), "{".to_owned(), "}".to_owned()) }
}

pub struct ErrorReporter_Metadata_Companion {
    pub empty: Inferred,
}

impl ErrorReporter_Metadata_Companion {
    pub fn new() -> Self {
        Self { empty: Metadata::new() }
    }
}

pub struct ErrorReporter_Companion {
    pub noop: ErrorReporter,
}

impl ErrorReporter_Companion {
    pub fn new() -> Self {
        Self { noop: todo!("translate CallExpression at Kotlin line 112") }
    }
}
