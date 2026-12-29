use std::sync::Arc;

use cortenql_errors::throwable::IllegalStateException;
use serde_json::json;

use super::map;
use crate::api::execution_input::ExecutionInput;

#[test]
fn new_has_only_the_text() {
    let input = ExecutionInput::new("query { me }");
    assert_eq!("query { me }", input.operation_text());
    assert!(input.variables().is_empty());
    assert!(input.operation_name().is_none() && input.request_context().is_none());
}

#[test]
fn builder_requires_operation_text() {
    assert!(ExecutionInput::builder().build().unwrap_err().is::<IllegalStateException>());
}

#[test]
fn builder_with_all_fields() {
    let text = "query GetUsers($userId: ID!) { users(userId: $userId) { name } }";
    let input = ExecutionInput::builder()
        .operation_text(text)
        .operation_name("GetUsers")
        .variables(map(json!({"userId": 456})))
        .request_context(Arc::new("test-context"))
        .build()
        .unwrap();
    assert_eq!(text, input.operation_text());
    assert_eq!(Some("GetUsers"), input.operation_name());
    assert_eq!(&map(json!({"userId": 456})), input.variables());
    let context = input.request_context().unwrap().downcast_ref::<&str>();
    assert_eq!(Some(&"test-context"), context);
}
