//! The failures of an execution, and how they become GraphQL errors.
//!
//! `execution` wraps what a resolver or the engine fails with into an error that knows the path and the
//! location of the field. When the field is completed, the error becomes the `GraphQLError` of the response,
//! with a classification that tells module failures from engine failures.
use std::fmt;

use apollo_compiler::ast::{FieldDefinition, Type};
use apollo_compiler::Node;
use cortenql_errors::error::{Error, Kind};
use cortenql_errors::errors_for_clients;
use cortenql_errors::types::{InternalError, ResolverError};
use cortenql_graphql::scalars::{CoercionError, CoercionStage};
use cortenql_graphql::source_location::SourceLocation;

use crate::api::graphql_error::{ErrorClassification, GraphQLError};
use crate::api::result_path::ResultPath;
use crate::runtime::execution::request::RequestState;

/// The field that has an error, for messages about it.
pub struct FailedField<'a> {
    /// The request.
    pub request: &'a RequestState,
    /// The name that the client gave its operation, if it did.
    pub operation_name: Option<&'a str>,
    /// The name of the object type that the field is on.
    pub parent_type: &'a str,
    /// The field in the schema.
    pub definition: &'a Node<FieldDefinition>,
    /// Where the field is in the response.
    pub path: &'a ResultPath,
    /// Where the field is in the document, if known.
    pub location: Option<SourceLocation>,
}
impl FailedField<'_> {
    /// An error with this message at the field.
    pub fn error(&self, message: impl Into<String>) -> GraphQLError {
        GraphQLError {
            path: Some(self.path.clone()),
            locations: Some(self.location.iter().cloned().collect()),
            ..GraphQLError::new(message)
        }
    }
}

/// `$wrap` is the function of `Error` that holds it: `attributed` if it says whose failure it is, or `of_kind`.
macro_rules! error_at_path {
    ($(#[$doc:meta])* $name:ident, $classification:literal, $wrap:ident) => {
        $(#[$doc])*
        #[derive(Debug, Clone)]
        pub struct $name {
            /// The path of the field in the response.
            pub path: ResultPath,
            /// Where the field is in the document, if known.
            pub location: Option<SourceLocation>,
            /// What went wrong.
            pub cause: Error,
        }
        impl $name {
            /// The error for the response: the message of the cause, with the path, the location and the
            /// classification of this kind of error.
            pub fn to_graphql_error(&self, field: &FailedField) -> GraphQLError {
                GraphQLError {
                    path: Some(self.path.clone()),
                    locations: Some(self.location.iter().cloned().collect()),
                    error_type: ErrorClassification::of($classification),
                    ..GraphQLError::new(message_for_client(&self.cause, &self.path, field))
                }
            }
        }
        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                self.cause.client_message().fmt(f)
            }
        }
        impl From<$name> for Error {
            fn from(error: $name) -> Self {
                let cause = error.cause.clone();
                Self::$wrap(Kind::Resolver, error, cause)
            }
        }
    };
}
error_at_path! {
    /// A failure that does not come from a data fetcher, but from the engine, an instrumentation or
    /// the coercion of a result.
    InternalEngineError, "CORTENQL_INTERNAL_ENGINE_EXCEPTION", of_kind
}
error_at_path! {
    /// A failure of a data fetcher, usually a resolver.
    FieldFetchingError, "CORTENQL_FIELD_FETCHING_EXCEPTION", attributed
}

impl InternalEngineError {
    /// The wrapped error. Wrapping it twice is a mistake, and gives an `InternalError`.
    pub fn wrap(cause: Error, path: ResultPath, location: Option<SourceLocation>) -> Error {
        if cause.is::<Self>() {
            return InternalError::new("InternalEngineError should not be recursively applied").into();
        }
        Self { path, location, cause }.into()
    }
    /// Wraps everything but errors that already know where they occurred.
    pub fn wrap_unless_located(cause: Error, path: &ResultPath, location: Option<SourceLocation>) -> Error {
        if cause.is::<FieldFetchingError>() || cause.is::<Self>() {
            return cause;
        }
        Self { path: path.clone(), location, cause }.into()
    }
}
impl FieldFetchingError {
    /// The wrapped error. One that is wrapped for this path already stays as it is: a resolver can pass on the
    /// failure of its own `ctx.query`, where a field can have the same path.
    pub fn wrap(cause: Error, path: ResultPath, location: Option<SourceLocation>) -> Error {
        if cause.downcast_ref::<Self>().is_some_and(|inner| inner.path == path) {
            return cause;
        }
        Self { path, location, cause }.into()
    }
}
/// What the client reads of a failure of the field at `path`. If that leaves something out, the log has it, and the
/// response too if the service wants that.
pub fn message_for_client(failure: &Error, path: &ResultPath, field: &FailedField) -> String {
    let show_details = field.request.error_details_enabled;
    if let Some(internal) = failure.downcast_ref::<InternalError>().filter(|_| show_details) {
        return format!("{internal}: {}", internal.detail());
    }
    if failure.has_hidden_message() {
        let operation = field.operation_name.unwrap_or("without a name");
        log::error!("The field {path} of the operation {operation} failed: {failure:?}");
        if show_details {
            return format!("{failure:?}");
        }
    }
    failure.client_message().to_string()
}
/// The error below all those that only say that something was cancelled. A cancellation without a cause is
/// returned as it is.
pub fn below_cancellations(error: &Error) -> &Error {
    below_wrappers(error, &|e| e.kind() == Kind::Cancelled)
}
/// The error that a resolver actually failed with: the cause below cancellations and the wrappers
/// `ResolverError` and `FieldFetchingError`.
pub fn error_of_resolver(error: &Error) -> &Error {
    below_wrappers(error, &|e| e.kind() == Kind::Cancelled || e.is::<ResolverError>() || e.is::<FieldFetchingError>())
}
/// Follows the causes while `is_wrapper` holds. Stops at a wrapper that has no cause.
fn below_wrappers<'a>(error: &'a Error, is_wrapper: &dyn Fn(&Error) -> bool) -> &'a Error {
    let mut current = error;
    while is_wrapper(current) {
        let Some(cause) = current.cause() else { break };
        current = cause;
    }
    current
}

/// A field could not be completed.
#[derive(Debug, Clone)]
pub struct FieldCompletionError {
    /// The errors for the response.
    pub errors: Vec<GraphQLError>,
    /// What went wrong. Its message is the message of this error.
    pub cause: Option<Error>,
}
impl FieldCompletionError {
    /// Turns the cause into an error for this field.
    ///
    /// An `InternalEngineError` keeps its own path and location. A scalar that cannot be serialized gives
    /// a "Can't serialize value" error without locations. Everything else is reported as an internal engine
    /// failure there.
    pub fn at(cause: Error, field: &FailedField) -> Self {
        let path = field.path;
        let error = if let Some(internal) = cause.downcast_ref::<InternalEngineError>() {
            internal.to_graphql_error(field)
        } else if let Some(coercing) = serialize_failure(&cause) {
            GraphQLError {
                path: Some(path.clone()),
                locations: None,
                ..GraphQLError::new(format!("Can't serialize value ({path}) : {}", coercing.message))
            }
        } else {
            let location = field.location.clone();
            InternalEngineError { path: path.clone(), location, cause: cause.clone() }.to_graphql_error(field)
        };
        Self { errors: vec![error], cause: Some(cause) }
    }
}
/// The cause as a failure to serialize a scalar, if it is one.
fn serialize_failure(cause: &Error) -> Option<&CoercionError> {
    cause.downcast_ref().filter(|coercing: &&CoercionError| coercing.stage == CoercionStage::Serialize)
}
impl fmt::Display for FieldCompletionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.cause.iter().try_for_each(|cause| cause.client_message().fmt(f))
    }
}
impl From<FieldCompletionError> for Error {
    fn from(error: FieldCompletionError) -> Self {
        let cause = error.cause.clone();
        Self::of_kind(Kind::Resolver, error, cause)
    }
}

/// A field that cannot be null is null, so the object around it has to be null.
#[derive(Debug, Clone)]
pub struct NonNullableFieldWasNullError {
    /// Where the null is in the response.
    pub path: ResultPath,
    /// The type of the value, if it could be null.
    pub ty: Type,
    /// The type around it: an object type, or a list if this is an item.
    pub around: Type,
}
impl NonNullableFieldWasNullError {
    /// The error for the response, at the path of the field and without locations.
    pub fn to_graphql_error(&self) -> GraphQLError {
        GraphQLError {
            path: Some(self.path.clone()),
            locations: None,
            error_type: ErrorClassification::NULL_VALUE_IN_NON_NULLABLE_FIELD,
            ..GraphQLError::new(self.to_string())
        }
    }
}
impl fmt::Display for NonNullableFieldWasNullError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Self { path, ty, around } = self;
        // The root path is empty in graphql-java's messages too.
        write!(
            f,
            "The field at path '{path}' was declared as a non null type, but the code involved in retrieving data has \
             wrongly returned a null value.  The graphql specification requires that the parent field be set to null, \
             or if that is non nullable that it bubble up null to its parent and so on. The non-nullable type is \
             '{ty}' within parent type '{around}'"
        )
    }
}
errors_for_clients!(NonNullableFieldWasNullError);

/// A resolver returned an object without a field that was selected.
#[derive(Debug)]
pub struct ResolverOutputMissingFieldError {
    /// The type of the object that the resolver returned.
    pub object_type: String,
    /// The selected field that the object did not have.
    pub field_name: String,
}
impl ResolverOutputMissingFieldError {
    /// The `code` extension of the error that the client sees.
    pub const GRAPHQL_ERROR_CODE: &'static str = "CORTENQL_RESOLVER_OUTPUT_MISSING_FIELD";
}
impl fmt::Display for ResolverOutputMissingFieldError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Resolver output did not contain requested field `{}.{}`", self.object_type, self.field_name)
    }
}
errors_for_clients!(ResolverOutputMissingFieldError);
