// Draft only. Source core/service/api/src/test/kotlin/viaduct/service/api/GraphQLErrorTest.kt
use std::collections::{HashMap, HashSet};
use vd_shared_graphql::source_location::SourceLocation;

// Kotlin line 8
pub struct GraphQLErrorTest {

}

impl GraphQLErrorTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn test_create_error_with_all_fields(&self) {
        let error = GraphQLError::new("User not found".to_owned(), vec!["user".to_owned(), "profile".to_owned(), 0], vec![SourceLocation::new(10, 5)], map_of(todo!("translate BinaryExpression at Kotlin line 15"), todo!("translate BinaryExpression at Kotlin line 15")));
        assert_eq!("User not found".to_owned(), error.message);
        assert_eq!(vec!["user".to_owned(), "profile".to_owned(), 0], error.path);
        assert_eq!(1, todo!("translate SafeQualifiedExpression at Kotlin line 20"));
        assert_eq!(10, todo!("translate SafeQualifiedExpression at Kotlin line 21"));
        assert_eq!(5, todo!("translate SafeQualifiedExpression at Kotlin line 22"));
        assert_eq!("NOT_FOUND".to_owned(), error.extensions.get("errorType".to_owned()));
        assert_eq!("User was not found".to_owned(), error.extensions.get("localizedMessage".to_owned()));
    }

    pub fn test_create_error_with_only_required_fields(&self) {
        let error = GraphQLError::new("Something went wrong".to_owned());
        assert_eq!("Something went wrong".to_owned(), error.message);
        assert_null(error.path);
        assert_null(error.locations);
        assert_eq!(HashMap::new(), error.extensions);
    }

    pub fn test_error_data_class_equality(&self) {
        let error1 = GraphQLError::new("Error".to_owned(), vec!["field".to_owned()], vec![SourceLocation::new(1, 1)]);
        let error2 = GraphQLError::new("Error".to_owned(), vec!["field".to_owned()], vec![SourceLocation::new(1, 1)]);
        let error3 = GraphQLError::new("Different error".to_owned(), vec!["field".to_owned()], vec![SourceLocation::new(1, 1)]);
        assert_eq!(error1, error2);
        assert(error1 != error3);
    }

    pub fn test_error_copy(&self) {
        let original = GraphQLError::new("Original error".to_owned(), vec!["user".to_owned()], map_of(todo!("translate BinaryExpression at Kotlin line 64")));
        let copied = original.copy("Copied error".to_owned());
        assert_eq!("Copied error".to_owned(), copied.message);
        assert_eq!(vec!["user".to_owned()], copied.path);
        assert_eq!(map_of(todo!("translate BinaryExpression at Kotlin line 70")), copied.extensions);
    }

    pub fn test_error_with_multiple_locations(&self) {
        let error = GraphQLError::new("Multiple locations".to_owned(), vec![SourceLocation::new(1, 5), SourceLocation::new(3, 10), SourceLocation::new(7, 1)]);
        assert_eq!(3, todo!("translate SafeQualifiedExpression at Kotlin line 84"));
        assert_eq!(1, todo!("translate SafeQualifiedExpression at Kotlin line 85"));
        assert_eq!(3, todo!("translate SafeQualifiedExpression at Kotlin line 86"));
        assert_eq!(7, todo!("translate SafeQualifiedExpression at Kotlin line 87"));
    }

    pub fn test_error_with_nested_path(&self) {
        let error = GraphQLError::new("Nested path error".to_owned(), vec!["query".to_owned(), "users".to_owned(), 0, "addresses".to_owned(), 2, "street".to_owned()]);
        assert_eq!(6, todo!("translate SafeQualifiedExpression at Kotlin line 97"));
        assert_eq!("query".to_owned(), todo!("translate SafeQualifiedExpression at Kotlin line 98"));
        assert_eq!(0, todo!("translate SafeQualifiedExpression at Kotlin line 99"));
        assert_eq!("street".to_owned(), todo!("translate SafeQualifiedExpression at Kotlin line 100"));
    }
}
