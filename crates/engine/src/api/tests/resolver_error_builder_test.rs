use std::sync::Arc;

use cortenql_errors::error::{Error, InvalidArgumentError};
use serde_json::json;

use super::{location, map, response_path};
use crate::api::error_builder::ErrorBuilder;
use crate::api::error_reporter::Metadata;
use crate::api::resolver_error::GraphQLError;
use crate::api::resolver_error_builder::{NoopResolverErrorBuilder, ResolverErrorBuilder};

#[test]
fn noop_handles_nothing() {
    let error = Error::message("test");
    assert_eq!(None, NoopResolverErrorBuilder.to_graphql_errors(&error, &Metadata::default()));
}

#[test]
fn closures_can_handle_some_errors_only() {
    let builder: Arc<dyn ResolverErrorBuilder> = Arc::new(|error: &Error, _: &Metadata| {
        let handled = error.downcast_ref::<InvalidArgumentError>()?;
        Some(vec![GraphQLError::new(format!("Invalid argument: {handled}")), GraphQLError::new("Related issue")])
    });
    let handled = InvalidArgumentError::new("Bad arg").into();
    let errors = builder.to_graphql_errors(&handled, &Metadata::default()).unwrap();
    assert_eq!(vec![GraphQLError::new("Invalid argument: Bad arg"), GraphQLError::new("Related issue")], errors);
    let unhandled = Error::message("other");
    assert_eq!(None, builder.to_graphql_errors(&unhandled, &Metadata::default()));
}

#[test]
fn works_with_the_error_builder() {
    let builder = |error: &Error, metadata: &Metadata| {
        let error = ErrorBuilder::from_metadata(metadata)
            .message(format!("Error: {}", error))
            .extension("errorClass", error.type_name());
        Some(vec![error.build()])
    };
    let metadata = Metadata {
        execution_path: Some(response_path!["user", "userName"]),
        source_location: Some(location(5, 10)),
        ..Metadata::default()
    };
    let error = Error::message("Database connection failed");
    let errors = builder.to_graphql_errors(&error, &metadata).unwrap();
    let expected = GraphQLError {
        message: "Error: Database connection failed".into(),
        path: Some(response_path!["user", "userName"]),
        locations: Some(vec![location(5, 10)]),
        extensions: map(json!({"errorClass": "MessageError"})),
    };
    assert_eq!(vec![expected], errors);
}
