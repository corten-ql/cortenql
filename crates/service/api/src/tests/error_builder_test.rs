// Draft only. Source core/service/api/src/test/kotlin/viaduct/service/api/spi/ErrorBuilderTest.kt
use std::collections::{HashMap, HashSet};
use vd_shared_graphql::source_location::SourceLocation;

// Kotlin line 9
pub struct ErrorBuilderTest {

}

impl ErrorBuilderTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn test_build_error_with_message_only(&self) {
        let error = ErrorBuilder::new_error()::message("Test error".to_owned())::build();
        assert_eq!("Test error".to_owned(), error.message);
        assert_null(error.path);
        assert_null(error.locations);
        assert_eq!(HashMap::new(), error.extensions);
    }

    pub fn test_build_error_with_all_fields(&self) {
        let location = SourceLocation::new(10, 5);
        let error = ErrorBuilder::new_error()::message("User not found".to_owned())::path(vec!["user".to_owned(), "profile".to_owned(), 0])::location(location)::extension("errorType".to_owned(), "NOT_FOUND".to_owned())::extension("localizedMessage".to_owned(), "User was not found".to_owned())::build();
        assert_eq!("User not found".to_owned(), error.message);
        assert_eq!(vec!["user".to_owned(), "profile".to_owned(), 0], error.path);
        assert_eq!(1, todo!("translate SafeQualifiedExpression at Kotlin line 37"));
        assert_eq!(location, todo!("translate SafeQualifiedExpression at Kotlin line 38"));
        assert_eq!("NOT_FOUND".to_owned(), error.extensions.get("errorType".to_owned()));
        assert_eq!("User was not found".to_owned(), error.extensions.get("localizedMessage".to_owned()));
    }

    pub fn test_build_error_with_multiple_locations(&self) {
        let location1 = SourceLocation::new(1, 1);
        let location2 = SourceLocation::new(5, 10);
        let error = ErrorBuilder::new_error()::message("Multiple errors".to_owned())::locations(vec![location1, location2])::build();
        assert_eq!(2, todo!("translate SafeQualifiedExpression at Kotlin line 53"));
        assert_eq!(location1, todo!("translate SafeQualifiedExpression at Kotlin line 54"));
        assert_eq!(location2, todo!("translate SafeQualifiedExpression at Kotlin line 55"));
    }

    pub fn test_build_error_with_extensions_map(&self) {
        let extensions = map_of(todo!("translate BinaryExpression at Kotlin line 61"), todo!("translate BinaryExpression at Kotlin line 62"), todo!("translate BinaryExpression at Kotlin line 63"));
        let error = ErrorBuilder::new_error()::message("Validation error".to_owned())::extensions(extensions)::build();
        assert_eq!("VALIDATION".to_owned(), error.extensions.get("errorType".to_owned()));
        assert_eq!("email".to_owned(), error.extensions.get("field".to_owned()));
        assert_eq!(400, error.extensions.get("code".to_owned()));
    }

    pub fn test_build_error_with_combined_extension_methods(&self) {
        let error = ErrorBuilder::new_error()::message("Error".to_owned())::extensions(map_of(todo!("translate BinaryExpression at Kotlin line 81")))::extension("key2".to_owned(), "value2".to_owned())::extension("key3".to_owned(), "value3".to_owned())::build();
        assert_not_null(error.extensions);
        assert_eq!("value1".to_owned(), error.extensions.get("key1".to_owned()));
        assert_eq!("value2".to_owned(), error.extensions.get("key2".to_owned()));
        assert_eq!("value3".to_owned(), error.extensions.get("key3".to_owned()));
    }

    pub fn test_builder_method_chaining_returns_same_instance(&self) {
        let builder = ErrorBuilder::new_error();
        let result1 = builder.message("Test".to_owned());
        let result2 = result1.path(vec!["field".to_owned()]);
        let result3 = result2.extension("key".to_owned(), "value".to_owned());
        assert_eq!(builder, result1);
        assert_eq!(result1, result2);
        assert_eq!(result2, result3);
    }

    pub fn test_new_error_with_metadata_populates_path_and_location(&self) {
        let source_location = SourceLocation::new(15, 20);
        let metadata = ErrorReporter::Metadata::new(vec!["query".to_owned(), "user".to_owned(), 0, "name".to_owned()], source_location);
        let error = ErrorBuilder::new_error(metadata)::message("Error with metadata".to_owned())::build();
        assert_eq!(vec!["query".to_owned(), "user".to_owned(), 0, "name".to_owned()], error.path);
        assert_eq!(1, todo!("translate SafeQualifiedExpression at Kotlin line 119"));
        assert_eq!(source_location, todo!("translate SafeQualifiedExpression at Kotlin line 120"));
    }

    pub fn test_new_error_with_empty_metadata(&self) {
        let metadata = ErrorReporter::metadata::empty;
        let error = ErrorBuilder::new_error(metadata)::message("Error with empty metadata".to_owned())::build();
        assert_eq!("Error with empty metadata".to_owned(), error.message);
        assert_null(error.path);
        assert_null(error.locations);
    }

    pub fn test_extension_overwrites_previous_value_for_same_key(&self) {
        let error = ErrorBuilder::new_error()::message("Test".to_owned())::extension("key".to_owned(), "value1".to_owned())::extension("key".to_owned(), "value2".to_owned())::build();
        assert_eq!("value2".to_owned(), error.extensions.get("key".to_owned()));
    }

    pub fn test_location_overwrites_locations(&self) {
        let location1 = SourceLocation::new(1, 1);
        let location2 = SourceLocation::new(2, 2);
        let location3 = SourceLocation::new(3, 3);
        let error = ErrorBuilder::new_error()::message("Test".to_owned())::locations(vec![location1, location2])::location(location3)::build();
        assert_eq!(1, todo!("translate SafeQualifiedExpression at Kotlin line 161"));
        assert_eq!(location3, todo!("translate SafeQualifiedExpression at Kotlin line 162"));
    }

    pub fn test_empty_extensions_are_empty_map_in_result(&self) {
        let error = ErrorBuilder::new_error()::message("Test".to_owned())::build();
        assert_eq!(HashMap::new(), error.extensions);
    }

    pub fn test_extensions_with_one_entry_are_not_null(&self) {
        let error = ErrorBuilder::new_error()::message("Test".to_owned())::extension("key".to_owned(), "value".to_owned())::build();
        assert_not_null(error.extensions);
        assert_eq!(1, error.extensions.len());
    }
}
