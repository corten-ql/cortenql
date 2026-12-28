//! The failures of an execution, and how they become GraphQL errors.
//!
//! `execution` wraps what a resolver or the engine fails with into an exception that knows the path and the
//! location of the field. When the field is completed, the exception becomes the `GraphQLError` of the response,
//! with a classification that tells module failures from engine failures.
use std::fmt;
use std::sync::Arc;

use cortenql_errors::errors_for_clients;
use cortenql_errors::exceptions::{InternalError, ResolverException};
use cortenql_errors::throwable::{Kind, Throwable};
use cortenql_graphql::scalars::{CoercingException, CoercionStage};
use cortenql_graphql::source_location::SourceLocation;

use crate::api::graphql_error::{ErrorClassification, GraphQLError};
use crate::api::result_path::ResultPath;
use crate::runtime::execution::parameters::ExecutionParameters;
use crate::runtime::execution::step_info::ExecutionStepInfo;

/// `$wrap` is the function of `Throwable` that holds it: `attributed` if it says whose failure it is, or `of_kind`.
macro_rules! exception_at_path {
    ($(#[$doc:meta])* $name:ident, $classification:literal, $wrap:ident) => {
        $(#[$doc])*
        #[derive(Debug, Clone)]
        pub struct $name {
            /// The path of the field in the response.
            pub path: ResultPath,
            /// Where the field is in the document, if known.
            pub location: Option<SourceLocation>,
            /// What went wrong.
            pub cause: Throwable,
        }
        impl $name {
            /// The error for the response: the message of the cause, with the path, the location and the
            /// classification of this kind of exception.
            pub fn to_graph_ql_error(&self, parameters: &ExecutionParameters) -> GraphQLError {
                GraphQLError {
                    path: Some(self.path.clone()),
                    locations: Some(self.location.iter().cloned().collect()),
                    error_type: ErrorClassification::of($classification),
                    ..GraphQLError::new(message_for_client(&self.cause, &self.path, parameters))
                }
            }
        }
        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                self.cause.client_message().fmt(f)
            }
        }
        impl From<$name> for Throwable {
            fn from(error: $name) -> Self {
                let cause = error.cause.clone();
                Self::$wrap(Kind::Resolver, error, cause)
            }
        }
    };
}
exception_at_path! {
    /// A failure that does not come from a data fetcher, but from the engine, an instrumentation or
    /// the coercion of a result.
    InternalEngineException, "CORTENQL_INTERNAL_ENGINE_EXCEPTION", of_kind
}
exception_at_path! {
    /// A failure of a data fetcher, usually a resolver.
    FieldFetchingException, "CORTENQL_FIELD_FETCHING_EXCEPTION", attributed
}

impl InternalEngineException {
    /// The wrapped exception. Wrapping it twice is a mistake, and gives an `InternalError`.
    pub fn wrap(cause: Throwable, path: ResultPath, location: Option<SourceLocation>) -> Throwable {
        if cause.is::<Self>() {
            return InternalError::new("InternalEngineException should not be recursively applied").into();
        }
        Self { path, location, cause }.into()
    }
    /// Wraps everything but exceptions that already know where they occurred.
    pub fn wrap_unless_located(cause: Throwable, path: &ResultPath, location: Option<SourceLocation>) -> Throwable {
        if cause.is::<FieldFetchingException>() || cause.is::<Self>() {
            return cause;
        }
        Self { path: path.clone(), location, cause }.into()
    }
}
impl FieldFetchingException {
    /// The wrapped exception. One that is wrapped for this path already stays as it is: a resolver can pass on the
    /// failure of its own `ctx.query`, where a field can have the same path.
    pub fn wrap(cause: Throwable, path: ResultPath, location: Option<SourceLocation>) -> Throwable {
        if cause.downcast_ref::<Self>().is_some_and(|inner| inner.path == path) {
            return cause;
        }
        Self { path, location, cause }.into()
    }
}
/// What the client reads of a failure of the field at `path`. If that leaves something out, the log has it, and the
/// response too if the service wants that.
pub fn message_for_client(failure: &Throwable, path: &ResultPath, parameters: &ExecutionParameters) -> String {
    let show_details = parameters.request.error_details_enabled;
    if let Some(internal) = failure.downcast_ref::<InternalError>().filter(|_| show_details) {
        return format!("{internal}: {}", internal.detail());
    }
    if failure.has_hidden_message() {
        let operation = parameters.constants.operation.operation_name.as_deref().unwrap_or("without a name");
        log::error!("The field {path} of the operation {operation} failed: {failure:?}");
        if show_details {
            return format!("{failure:?}");
        }
    }
    failure.client_message().to_string()
}
/// The exception below all those that only say that something was cancelled. A cancellation without a cause is
/// returned as it is.
pub fn unwrap_concurrency_wrappers(exception: &Throwable) -> &Throwable {
    unwrap_exception(exception, &|e| e.kind() == Kind::Cancelled)
}
/// The exception that a resolver actually failed with: the cause below cancellations and the wrappers
/// `ResolverException` and `FieldFetchingException`.
pub fn unwrap_exception_for_error(exception: &Throwable) -> &Throwable {
    unwrap_exception(exception, &|e| {
        e.kind() == Kind::Cancelled || e.is::<ResolverException>() || e.is::<FieldFetchingException>()
    })
}
/// Follows the causes while `is_wrapper` holds. Stops at a wrapper that has no cause.
fn unwrap_exception<'a>(exception: &'a Throwable, is_wrapper: &dyn Fn(&Throwable) -> bool) -> &'a Throwable {
    let mut current = exception;
    while is_wrapper(current) {
        let Some(cause) = current.cause() else { break };
        current = cause;
    }
    current
}

/// A field could not be completed.
#[derive(Debug, Clone)]
pub struct FieldCompletionException {
    /// The errors for the response.
    pub errors: Vec<GraphQLError>,
    /// What went wrong. Its message is the message of this exception.
    pub cause: Option<Throwable>,
}
impl FieldCompletionException {
    /// Turns the cause into an error for the field of `parameters`.
    ///
    /// An `InternalEngineException` keeps its own path and location. A scalar that cannot be serialized gives
    /// a "Can't serialize value" error without locations. Everything else is reported as an internal engine
    /// failure there.
    pub fn at(cause: Throwable, location: Option<SourceLocation>, parameters: &ExecutionParameters) -> Self {
        let path = parameters.path();
        let error = if let Some(internal) = cause.downcast_ref::<InternalEngineException>() {
            internal.to_graph_ql_error(parameters)
        } else if let Some(coercing) = serialize_failure(&cause) {
            GraphQLError {
                path: Some(path.clone()),
                locations: None,
                ..GraphQLError::new(format!("Can't serialize value ({path}) : {}", coercing.message))
            }
        } else {
            InternalEngineException { path: path.clone(), location, cause: cause.clone() }.to_graph_ql_error(parameters)
        };
        Self { errors: vec![error], cause: Some(cause) }
    }
}
/// The cause as a failure to serialize a scalar, if it is one.
fn serialize_failure(cause: &Throwable) -> Option<&CoercingException> {
    cause.downcast_ref().filter(|coercing: &&CoercingException| coercing.stage == CoercionStage::Serialize)
}
impl fmt::Display for FieldCompletionException {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.cause.iter().try_for_each(|cause| cause.client_message().fmt(f))
    }
}
impl From<FieldCompletionException> for Throwable {
    fn from(error: FieldCompletionException) -> Self {
        let cause = error.cause.clone();
        Self::of_kind(Kind::Resolver, error, cause)
    }
}

/// A field that cannot be null is null, so the object around it has to be null.
#[derive(Debug, Clone)]
pub struct NonNullableFieldWasNullException {
    /// The field that is null: its path, its type and its parent.
    pub step_info: Arc<ExecutionStepInfo>,
}
impl NonNullableFieldWasNullException {
    /// The error for the response, at the path of the field and without locations.
    pub fn to_graph_ql_error(&self) -> GraphQLError {
        GraphQLError {
            path: Some(self.step_info.path.clone()),
            locations: None,
            error_type: ErrorClassification::NULL_VALUE_IN_NON_NULLABLE_FIELD,
            ..GraphQLError::new(self.to_string())
        }
    }
}
impl fmt::Display for NonNullableFieldWasNullException {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let ExecutionStepInfo { path, parent, .. } = &*self.step_info;
        // The root path is empty in graphql-java's messages too.
        write!(
            f,
            "The field at path '{path}' was declared as a non null type, but the code involved in retrieving data has \
             wrongly returned a null value.  The graphql specification requires that the parent field be set to null, \
             or if that is non nullable that it bubble up null to its parent and so on. The non-nullable type is '{}'",
            self.step_info.unwrapped_non_null_type()
        )?;
        match parent {
            Some(parent) => write!(f, " within parent type '{}'", parent.unwrapped_non_null_type()),
            None => Ok(()),
        }
    }
}
errors_for_clients!(NonNullableFieldWasNullException);

/// The concrete type of an object is not one that its field allows. The text is the message.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnresolvedTypeException(pub String);
impl fmt::Display for UnresolvedTypeException {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}
errors_for_clients!(UnresolvedTypeException);
