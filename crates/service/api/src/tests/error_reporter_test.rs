use std::sync::{Arc, Mutex};

use serde_json::json;
use vd_shared_errors::throwable::Throwable;

use super::{location, object, response_path};
use crate::error_reporter::{ErrorReporter, Metadata, NoopErrorReporter};

fn some(text: &str) -> Option<String> {
    Some(text.to_owned())
}

#[test]
fn to_extensions_includes_graphql_error_fields() {
    let metadata = Metadata {
        field_name: some("field1"),
        parent_type: some("ParentType1"),
        operation_name: some("Operation1"),
        is_framework_error: Some(true),
        resolvers: Some(vec!["Resolver1".into(), "Resolver2".into()]),
        ..Metadata::default()
    };
    let expected = json!({
        "fieldName": "field1",
        "parentType": "ParentType1",
        "operationName": "Operation1",
        "isFrameworkError": "true",
        "resolvers": "Resolver1 > Resolver2"
    });
    assert_eq!(object(expected), metadata.to_extensions());
}

#[test]
fn to_extensions_omits_everything_else() {
    let metadata = Metadata {
        field_name: some("field1"),
        request_context: Some(Arc::new("ctx")),
        execution_path: Some(response_path!["user", 0]),
        source_location: Some(location(1, 1)),
        component_name: some("component"),
        ..Metadata::default()
    };
    assert_eq!(object(json!({"fieldName": "field1"})), metadata.to_extensions());
}

#[test]
fn to_extensions_with_empty_metadata() {
    assert!(Metadata::default().to_extensions().is_empty());
}

#[test]
fn metadata_to_string() {
    let metadata = Metadata {
        field_name: some("field1"),
        operation_name: some("Op1"),
        is_framework_error: Some(false),
        resolvers: Some(vec!["A".into(), "B".into()]),
        ..Metadata::default()
    };
    assert_eq!("{field1, Op1, false, [A, B]}", metadata.to_string());
    assert_eq!("{}", Metadata::default().to_string());
}

#[test]
fn metadata_equality() {
    let context: Arc<&str> = Arc::new("ctx");
    let metadata = Metadata { request_context: Some(context), ..Metadata::default() };
    assert_eq!(metadata, metadata.clone());
    assert_ne!(metadata, Metadata::default());
    assert_ne!(metadata, Metadata { request_context: Some(Arc::new("ctx")), ..Metadata::default() });
    assert_ne!(Metadata { is_suboperation: true, ..Metadata::default() }, Metadata::default());
}

#[test]
fn noop_reporter_accepts_errors() {
    NoopErrorReporter.report_resolver_error(&Throwable::message("test"), "test", &Metadata::default());
}

#[test]
fn closures_are_reporters() {
    let captured = Arc::new(Mutex::new(String::new()));
    let sink = captured.clone();
    let reporter: Arc<dyn ErrorReporter> =
        Arc::new(move |_: &Throwable, message: &str, _: &Metadata| *sink.lock().unwrap() = message.to_owned());
    reporter.report_resolver_error(&Throwable::message("error"), "captured message", &Metadata::default());
    assert_eq!("captured message", *captured.lock().unwrap());
}
