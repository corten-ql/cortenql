use std::sync::Arc;

use serde_json::json;
use vd_shared_errors::throwable::{IllegalArgumentException, IllegalStateException};

use super::object;
use crate::execution_input::ExecutionInput;

#[test]
fn new_generates_required_ids() {
    let input = ExecutionInput::new("query { me }");
    assert_eq!("query { me }", input.operation_text());
    assert!(input.variables().is_empty());
    assert_eq!(36, input.execution_id().len());
    assert_ne!(input.execution_id(), ExecutionInput::new("query { me }").execution_id());
}

/// The expected values are those of Kotlin's `hashCode().toString(16)`.
#[test]
fn operation_id_is_the_jvm_hash_of_the_text() {
    assert_eq!("0", ExecutionInput::new("").operation_id());
    assert_eq!("61", ExecutionInput::new("a").operation_id());
    assert_eq!("5e918d2", ExecutionInput::new("hello").operation_id());
    // The shortest well-known text with the smallest hash, Int.MIN_VALUE.
    assert_eq!("-80000000", ExecutionInput::new("polygenelubricants").operation_id());
    let named = ExecutionInput::builder().operation_text("a").operation_name("Op").build().unwrap();
    assert_eq!("61-Op", named.operation_id());
}

#[test]
fn builder_requires_operation_text() {
    assert!(ExecutionInput::builder().build().unwrap_err().is::<IllegalStateException>());
}

#[test]
fn builder_rejects_blank_ids() {
    let blank_operation = ExecutionInput::builder().operation_text("{ a }").operation_id(" ").build();
    assert!(blank_operation.unwrap_err().is::<IllegalArgumentException>());
    let blank_execution = ExecutionInput::builder().operation_text("{ a }").execution_id("").build();
    let error = blank_execution.unwrap_err();
    assert_eq!("IllegalArgumentException: executionId cannot be blank", error.to_string());
}

#[test]
fn builder_with_all_fields() {
    let text = "query GetUsers($userId: ID!) { users(userId: $userId) { name } }";
    let input = ExecutionInput::builder()
        .operation_text(text)
        .operation_name("GetUsers")
        .operation_id("operation")
        .execution_id("execution")
        .variables(object(json!({"userId": 456})))
        .request_context(Arc::new("test-context"))
        .build()
        .unwrap();
    assert_eq!(text, input.operation_text());
    assert_eq!(Some("GetUsers"), input.operation_name());
    assert_eq!("operation", input.operation_id());
    assert_eq!("execution", input.execution_id());
    assert_eq!(&object(json!({"userId": 456})), input.variables());
    let context = input.request_context().unwrap().downcast_ref::<&str>();
    assert_eq!(Some(&"test-context"), context);
}
