use std::sync::Arc;

use cortenql_errors::error::MessageError;
use serde_json::json;

use super::map;
use crate::api::execution_input::ExecutionInput;
use crate::api::schema_id::SchemaId;

#[test]
fn new_has_only_the_text_and_the_schema() {
    let input = ExecutionInput::new("query { me }", SchemaId::Base);
    assert_eq!(("query { me }", &SchemaId::Base), (&*input.operation_text, &input.schema_id));
    assert!(input.variables.is_empty());
    assert!(input.operation_name.is_none() && input.request_context.is_none());
}

#[test]
fn builder_requires_operation_text_and_schema() {
    let builder = ExecutionInput::builder;
    assert!(builder().schema_id(SchemaId::Base).build().unwrap_err().is::<MessageError>());
    let error = builder().operation_text("{ me }").build().err().unwrap();
    assert!(error.to_string().contains("schema_id"), "{error}");
}

#[test]
fn builder_with_all_fields() {
    let text = "query GetUsers($userId: ID!) { users(userId: $userId) { name } }";
    let input = ExecutionInput::builder()
        .schema_id(SchemaId::Base)
        .operation_text(text)
        .operation_name("GetUsers")
        .variables(map(json!({"userId": 456})))
        .request_context(Arc::new("test-context"))
        .build()
        .unwrap();
    assert_eq!(text, &input.operation_text);
    assert_eq!(Some("GetUsers"), input.operation_name.as_deref());
    assert_eq!(&map(json!({"userId": 456})), &input.variables);
    let context = input.request_context.as_ref().unwrap().downcast_ref::<&str>();
    assert_eq!(Some(&"test-context"), context);
}
