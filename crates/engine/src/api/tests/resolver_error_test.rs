use super::{location, response_path};
use crate::api::resolver_error::GraphQLError;

#[test]
fn create_error_with_only_required_fields() {
    let error = GraphQLError::new("Something went wrong");
    assert_eq!("Something went wrong", error.message);
    assert_eq!(None, error.path);
    assert_eq!(None, error.locations);
    assert!(error.extensions.is_empty());
}

#[test]
fn errors_compare_by_value() {
    let error = |message: &str| GraphQLError {
        path: Some(response_path!["query", "users", 0, "street"]),
        locations: Some(vec![location(1, 1)]),
        ..GraphQLError::new(message)
    };
    assert_eq!(error("Error"), error("Error"));
    assert_ne!(error("Error"), error("Different error"));
}
