use std::sync::Arc;

use cortenql_errors::throwable::{IllegalArgumentException, Throwable};
use serde_json::json;

use super::{location, map, response_path};
use crate::api::error_builder::ErrorBuilder;
use crate::api::error_reporter::Metadata;
use crate::api::resolver_error::GraphQLError;
use crate::api::resolver_error_builder::{NoopResolverErrorBuilder, ResolverErrorBuilder};

#[test]
fn noop_handles_nothing() {
    let error = Throwable::message("test");
    assert_eq!(None, NoopResolverErrorBuilder.exception_to_graph_ql_error(&error, &Metadata::default()));
}

#[test]
fn closures_can_handle_some_exceptions_only() {
    let builder: Arc<dyn ResolverErrorBuilder> = Arc::new(|throwable: &Throwable, _: &Metadata| {
        let handled = throwable.downcast_ref::<IllegalArgumentException>()?;
        Some(vec![GraphQLError::new(format!("Invalid argument: {handled}")), GraphQLError::new("Related issue")])
    });
    let handled = IllegalArgumentException::new("Bad arg").into();
    let errors = builder.exception_to_graph_ql_error(&handled, &Metadata::default()).unwrap();
    assert_eq!(vec![GraphQLError::new("Invalid argument: Bad arg"), GraphQLError::new("Related issue")], errors);
    let unhandled = Throwable::message("other");
    assert_eq!(None, builder.exception_to_graph_ql_error(&unhandled, &Metadata::default()));
}

#[test]
fn works_with_the_error_builder() {
    let builder = |throwable: &Throwable, metadata: &Metadata| {
        let error = ErrorBuilder::from_metadata(metadata)
            .message(format!("Error: {}", throwable))
            .extension("exceptionClass", throwable.class_name());
        Some(vec![error.build()])
    };
    let metadata = Metadata {
        execution_path: Some(response_path!["user", "userName"]),
        source_location: Some(location(5, 10)),
        ..Metadata::default()
    };
    let exception = Throwable::message("Database connection failed");
    let errors = builder.exception_to_graph_ql_error(&exception, &metadata).unwrap();
    let expected = GraphQLError {
        message: "Error: Database connection failed".into(),
        path: Some(response_path!["user", "userName"]),
        locations: Some(vec![location(5, 10)]),
        extensions: map(json!({"exceptionClass": "MessageError"})),
    };
    assert_eq!(vec![expected], errors);
}
