use serde_json::json;

use super::{location, object, response_path};
use crate::error_builder::ErrorBuilder;
use crate::error_reporter::Metadata;

#[test]
fn build_error_with_message_only() {
    let error = ErrorBuilder::new_error().message("Test error").build();
    assert_eq!("Test error", error.message);
    assert_eq!(None, error.path);
    assert_eq!(None, error.locations);
    assert!(error.extensions.is_empty());
}

#[test]
fn build_error_with_all_fields() {
    let error = ErrorBuilder::new_error()
        .message("User not found")
        .path(response_path!["user", "profile", 0])
        .location(location(10, 5))
        .extension("errorType", "NOT_FOUND")
        .extension("localizedMessage", "User was not found")
        .build();
    assert_eq!("User not found", error.message);
    assert_eq!(Some(response_path!["user", "profile", 0]), error.path);
    assert_eq!(Some(vec![location(10, 5)]), error.locations);
    assert_eq!(
        object(json!({"errorType": "NOT_FOUND", "localizedMessage": "User was not found"})),
        error.extensions
    );
}

#[test]
fn build_error_with_multiple_locations() {
    let locations = vec![location(1, 1), location(5, 10)];
    let error = ErrorBuilder::new_error().locations(locations.clone()).build();
    assert_eq!(Some(locations), error.locations);
}

#[test]
fn build_error_with_combined_extension_methods() {
    let error = ErrorBuilder::new_error()
        .extensions(object(json!({"key1": "value1", "code": 400})))
        .extension("key2", "value2")
        .build();
    assert_eq!(object(json!({"key1": "value1", "code": 400, "key2": "value2"})), error.extensions);
}

#[test]
fn metadata_populates_path_and_location() {
    let metadata = Metadata {
        execution_path: Some(response_path!["query", "user", 0, "name"]),
        source_location: Some(location(15, 20)),
        ..Metadata::default()
    };
    let error = ErrorBuilder::from_metadata(&metadata).message("Error with metadata").build();
    assert_eq!(Some(response_path!["query", "user", 0, "name"]), error.path);
    assert_eq!(Some(vec![location(15, 20)]), error.locations);
}

#[test]
fn empty_metadata_populates_nothing() {
    let error = ErrorBuilder::from_metadata(&Metadata::default()).message("Error").build();
    assert_eq!("Error", error.message);
    assert_eq!(None, error.path);
    assert_eq!(None, error.locations);
}

#[test]
fn extension_overwrites_previous_value_for_same_key() {
    let error = ErrorBuilder::new_error().extension("key", "value1").extension("key", "value2").build();
    assert_eq!(object(json!({"key": "value2"})), error.extensions);
}

#[test]
fn location_overwrites_locations() {
    let error = ErrorBuilder::new_error()
        .locations(vec![location(1, 1), location(2, 2)])
        .location(location(3, 3))
        .build();
    assert_eq!(Some(vec![location(3, 3)]), error.locations);
}
