// Draft only. Source core/service/api/src/test/kotlin/viaduct/service/api/spi/ResolverErrorBuilderTest.kt
use std::collections::{HashMap, HashSet};
use vd_shared_graphql::source_location::SourceLocation;
use crate::graph_ql_error::GraphQLError;

// Kotlin line 10
pub struct ResolverErrorBuilderTest {

}

impl ResolverErrorBuilderTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn test_no_op_implementation_returns_null(&self) {
        let builder = ResolverErrorBuilder::noop;
        let result = builder.exception_to_graph_ql_error(RuntimeException::new("test".to_owned()), ErrorReporter::Metadata::new());
        assert_null(result);
    }

    pub fn test_functional_interface_implementation(&self) {
        let custom_builder = todo!("translate CallExpression at Kotlin line 24");
        let metadata = ErrorReporter::Metadata::new(vec!["query".to_owned(), "user".to_owned()], SourceLocation::new(10, 5));
        let result = custom_builder.exception_to_graph_ql_error(RuntimeException::new("Something failed".to_owned()), metadata);
        assert_not_null(result);
        assert_eq!(1, todo!("translate PostfixExpression at Kotlin line 46").len());
        assert_eq!("Custom error: Something failed".to_owned(), result[0].message);
        assert_eq!(vec!["query".to_owned(), "user".to_owned()], result[0].path);
        assert_eq!(10, todo!("translate SafeQualifiedExpression at Kotlin line 49"));
        assert_eq!("CUSTOM".to_owned(), result[0].extensions.get("errorType".to_owned()));
    }

    pub fn test_builder_can_return_multiple_errors(&self) {
        let multi_error_builder = todo!("translate CallExpression at Kotlin line 55");
        let result = multi_error_builder.exception_to_graph_ql_error(IllegalArgumentException::new("Invalid input".to_owned()), ErrorReporter::Metadata::new());
        assert_not_null(result);
        assert_eq!(3, todo!("translate PostfixExpression at Kotlin line 69").len());
        assert_eq!("Error 1: Invalid input".to_owned(), result[0].message);
        assert_eq!("Error 2: Related issue".to_owned(), result[1].message);
        assert_eq!("Error 3: Recommendation".to_owned(), result[2].message);
    }

    pub fn test_builder_can_selectively_handle_exceptions(&self) {
        todo!("translate Class at Kotlin line 77");
        let selective_builder = todo!("translate CallExpression at Kotlin line 81");
        let custom_result = selective_builder.exception_to_graph_ql_error(CustomException::new("Custom failure".to_owned()), ErrorReporter::Metadata::new());
        assert_not_null(custom_result);
        assert_eq!("CUSTOM_ERROR".to_owned(), todo!("translate PostfixExpression at Kotlin line 104")[0].extensions.get("errorType".to_owned()));
        let illegal_arg_result = selective_builder.exception_to_graph_ql_error(IllegalArgumentException::new("Bad arg".to_owned()), ErrorReporter::Metadata::new());
        assert_not_null(illegal_arg_result);
        assert_eq!("INVALID_ARGUMENT".to_owned(), todo!("translate PostfixExpression at Kotlin line 111")[0].extensions.get("errorType".to_owned()));
        let unhandled_result = selective_builder.exception_to_graph_ql_error(NullPointerException::new("null".to_owned()), ErrorReporter::Metadata::new());
        assert_null(unhandled_result);
    }

    pub fn test_builder_with_error_builder_helper(&self) {
        let builder_using_helper = todo!("translate CallExpression at Kotlin line 122");
        let metadata = ErrorReporter::Metadata::new("userName".to_owned(), "User".to_owned(), vec!["user".to_owned(), "userName".to_owned()], SourceLocation::new(5, 10));
        let result = builder_using_helper.exception_to_graph_ql_error(RuntimeException::new("Database connection failed".to_owned()), metadata);
        assert_not_null(result);
        assert_eq!(1, todo!("translate PostfixExpression at Kotlin line 146").len());
        assert_eq!("Error: Database connection failed".to_owned(), result[0].message);
        assert_eq!(vec!["user".to_owned(), "userName".to_owned()], result[0].path);
        assert_eq!(5, todo!("translate SafeQualifiedExpression at Kotlin line 149"));
        assert_eq!("INTERNAL_ERROR".to_owned(), result[0].extensions.get("errorType".to_owned()));
        assert_eq!("RuntimeException".to_owned(), result[0].extensions.get("exceptionClass".to_owned()));
    }

    pub fn test_builder_returns_empty_list_instead_of_null(&self) {
        let empty_list_builder = todo!("translate CallExpression at Kotlin line 156");
        let result = empty_list_builder.exception_to_graph_ql_error(RuntimeException::new("error".to_owned()), ErrorReporter::Metadata::new());
        assert_not_null(result);
        assert_eq!(0, todo!("translate PostfixExpression at Kotlin line 164").len());
    }
}
