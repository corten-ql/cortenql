// Draft only. Source core/service/api/src/test/kotlin/viaduct/service/api/spi/ErrorReporterTest.kt
use std::collections::{HashMap, HashSet};
use vd_shared_graphql::source_location::SourceLocation;

// Kotlin line 9
pub struct ErrorReporterTest {

}

impl ErrorReporterTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn test_metadata_with_all_fields(&self) {
        let source_location = SourceLocation::new(10, 5);
        let metadata = ErrorReporter::Metadata::new("username".to_owned(), "User".to_owned(), "GetUser".to_owned(), false, vec!["UserResolver".to_owned(), "ProfileResolver".to_owned()], vec!["user".to_owned(), "profile".to_owned(), 0], source_location, "requestContextObject".to_owned(), "UserComponent".to_owned());
        assert_eq!("username".to_owned(), metadata.field_name);
        assert_eq!("User".to_owned(), metadata.parent_type);
        assert_eq!("GetUser".to_owned(), metadata.operation_name);
        assert_eq!(false, metadata.is_framework_error);
        assert_eq!(vec!["UserResolver".to_owned(), "ProfileResolver".to_owned()], metadata.resolvers);
        assert_eq!(vec!["user".to_owned(), "profile".to_owned(), 0], metadata.execution_path);
        assert_eq!(source_location, metadata.source_location);
        assert_eq!("requestContextObject".to_owned(), metadata.request_context);
        assert_eq!("UserComponent".to_owned(), metadata.component_name);
    }

    pub fn test_metadata_with_default_values(&self) {
        let metadata = ErrorReporter::Metadata::new();
        assert_null(metadata.field_name);
        assert_null(metadata.parent_type);
        assert_null(metadata.operation_name);
        assert_null(metadata.is_framework_error);
        assert_null(metadata.resolvers);
        assert_null(metadata.execution_path);
        assert_null(metadata.source_location);
        assert_null(metadata.request_context);
        assert_null(metadata.component_name);
    }

    pub fn test_metadata_empty_companion_object(&self) {
        let empty = ErrorReporter::metadata::empty;
        assert_null(empty.field_name);
        assert_null(empty.parent_type);
        assert_null(empty.operation_name);
        assert_eq!(ErrorReporter::Metadata::new(), empty);
    }

    pub fn to_extensions_includes_graphql_error_fields(&self) {
        let metadata = ErrorReporter::Metadata::new("field1".to_owned(), "ParentType1".to_owned(), "Operation1".to_owned(), true, vec!["Resolver1".to_owned(), "Resolver2".to_owned()]);
        let extensions = metadata.to_extensions();
        assert_eq!("field1".to_owned(), extensions["fieldName".to_owned()]);
        assert_eq!("ParentType1".to_owned(), extensions["parentType".to_owned()]);
        assert_eq!("Operation1".to_owned(), extensions["operationName".to_owned()]);
        assert_eq!("true".to_owned(), extensions["isFrameworkError".to_owned()]);
        assert_eq!("Resolver1 > Resolver2".to_owned(), extensions["resolvers".to_owned()]);
    }

    pub fn to_extensions_omits_request_context_and_execution_path(&self) {
        let metadata = ErrorReporter::Metadata::new("field1".to_owned(), "ctx".to_owned(), vec!["user".to_owned(), 0], SourceLocation::new(1, 1));
        let extensions = metadata.to_extensions();
        assert_eq!("field1".to_owned(), extensions["fieldName".to_owned()]);
        assert_null(extensions["requestContext".to_owned()]);
        assert_null(extensions["executionPath".to_owned()]);
        assert_null(extensions["sourceLocation".to_owned()]);
    }

    pub fn to_extensions_with_partial_fields(&self) {
        let metadata = ErrorReporter::Metadata::new("field1".to_owned(), "ParentType1".to_owned());
        let extensions = metadata.to_extensions();
        assert_eq!("field1".to_owned(), extensions["fieldName".to_owned()]);
        assert_eq!("ParentType1".to_owned(), extensions["parentType".to_owned()]);
        assert_null(extensions["operationName".to_owned()]);
        assert_null(extensions["isFrameworkError".to_owned()]);
        assert_null(extensions["resolvers".to_owned()]);
    }

    pub fn to_extensions_with_empty_metadata(&self) {
        let metadata = ErrorReporter::Metadata::new();
        assert!(metadata.to_extensions().is_empty());
    }

    pub fn test_metadata_to_string(&self) {
        let metadata = ErrorReporter::Metadata::new("field1".to_owned(), "Type1".to_owned(), "Op1".to_owned());
        let str = metadata.to_string();
        assert!(str.contains("field1".to_owned()));
        assert!(str.contains("Type1".to_owned()));
        assert!(str.contains("Op1".to_owned()));
    }

    pub fn test_error_reporter_no_op_implementation(&self) {
        let reporter = ErrorReporter::noop;
        reporter.report_resolver_error(RuntimeException::new("test".to_owned()), "test message".to_owned(), ErrorReporter::Metadata::new());
    }

    pub fn test_error_reporter_functional_interface(&self) {
        let mut captured_message = "".to_owned();
        let reporter = todo!("translate CallExpression at Kotlin line 146");
        reporter.report_resolver_error(RuntimeException::new("error".to_owned()), "captured message".to_owned(), ErrorReporter::Metadata::new());
        assert_eq!("captured message".to_owned(), captured_message);
    }
}
