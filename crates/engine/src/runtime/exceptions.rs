//! The failures of an execution, and how they become GraphQL errors.
//!
//! `execution` wraps what a resolver or the engine fails with into an exception that knows the path and the
//! location of the field. When the field is completed, the exception becomes the `GraphQLError` of the response,
//! with a classification that tells tenant failures from engine failures.
use std::fmt;
use std::sync::Arc;

use cortenql_errors::exceptions::TenantResolverException;
use cortenql_errors::throwable::{CortenQLException, IllegalArgumentException, Throwable};
use cortenql_graphql::scalars::{CoercingException, CoercionStage};
use cortenql_graphql::source_location::SourceLocation;

use crate::api::graphql_error::{ErrorClassification, GraphQLError};
use crate::api::result_path::ResultPath;
use crate::runtime::execution::step_info::ExecutionStepInfo;

macro_rules! exception_at_path {
    ($(#[$doc:meta])* $name:ident, $classification:literal, passthrough: $passthrough:literal) => {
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
            pub fn to_graph_ql_error(&self) -> GraphQLError {
                GraphQLError {
                    path: Some(self.path.clone()),
                    locations: Some(self.location.iter().cloned().collect()),
                    error_type: ErrorClassification::of($classification),
                    ..GraphQLError::new((*self.cause).to_string())
                }
            }
        }
        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                fmt::Display::fmt(&*self.cause, f)
            }
        }
        impl std::error::Error for $name {}
        impl CortenQLException for $name {
            fn is_passthrough(&self) -> bool {
                $passthrough
            }
            fn throwable_cause(&self) -> Option<&Throwable> {
                Some(&self.cause)
            }
        }
    };
}
exception_at_path! {
    /// A failure that does not come from a data fetcher, but from the engine, an instrumentation or
    /// the coercion of a result.
    InternalEngineException, "CORTENQL_INTERNAL_ENGINE_EXCEPTION", passthrough: false
}
exception_at_path! {
    /// A failure of a data fetcher, usually a resolver.
    FieldFetchingException, "CORTENQL_FIELD_FETCHING_EXCEPTION", passthrough: true
}

impl InternalEngineException {
    /// The wrapped exception. Wrapping it twice is a mistake, and gives an `IllegalArgumentException`.
    pub fn wrap(cause: Throwable, path: ResultPath, location: Option<SourceLocation>) -> Throwable {
        if cause.is::<Self>() {
            return illegal_argument("InternalEngineException should not be recursively applied");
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
    /// The wrapped exception. Wrapping it twice for one field is a mistake, and gives an
    /// `IllegalArgumentException`.
    pub fn wrap(cause: Throwable, path: ResultPath, location: Option<SourceLocation>) -> Throwable {
        if cause.downcast_ref::<Self>().is_some_and(|inner| inner.path == path) {
            return illegal_argument("FieldFetchingException should not be recursively applied for the same field");
        }
        Self { path, location, cause }.into()
    }
}
/// An `IllegalArgumentException` with this message.
fn illegal_argument(message: &str) -> Throwable {
    IllegalArgumentException(message.into()).into()
}

/// The exception below all those that only say that something was cancelled. A cancellation without a cause is
/// returned as it is.
pub fn unwrap_concurrency_wrappers(exception: &Throwable) -> &Throwable {
    unwrap_exception(exception, &|e| e.is_cancellation())
}
/// The exception that a resolver actually failed with: the cause below cancellations and the wrappers
/// `TenantResolverException` and `FieldFetchingException`.
pub fn unwrap_exception_for_error(exception: &Throwable) -> &Throwable {
    unwrap_exception(exception, &|e| {
        e.is_cancellation() || e.is::<TenantResolverException>() || e.is::<FieldFetchingException>()
    })
}
/// Follows the causes while `is_wrapper` holds. Stops at a wrapper that has no cause.
fn unwrap_exception<'a>(exception: &'a Throwable, is_wrapper: &dyn Fn(&Throwable) -> bool) -> &'a Throwable {
    let mut current = exception;
    while is_wrapper(current) {
        let Some(cause) = current.throwable_cause() else { break };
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
    /// Turns the cause into an error for the field at `path`.
    ///
    /// An `InternalEngineException` keeps its own path and location. A scalar that cannot be serialized gives
    /// a "Can't serialize value" error without locations. Everything else is reported as an internal engine
    /// failure at `path`.
    pub fn at(cause: Throwable, path: &ResultPath, location: Option<SourceLocation>) -> Self {
        let error = if let Some(internal) = cause.downcast_ref::<InternalEngineException>() {
            internal.to_graph_ql_error()
        } else if let Some(coercing) = serialize_failure(&cause) {
            GraphQLError {
                path: Some(path.clone()),
                locations: None,
                ..GraphQLError::new(format!("Can't serialize value ({path}) : {}", coercing.message))
            }
        } else {
            InternalEngineException { path: path.clone(), location, cause: cause.clone() }.to_graph_ql_error()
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
        self.cause.iter().try_for_each(|cause| cause.fmt(f))
    }
}
impl std::error::Error for FieldCompletionException {}
impl CortenQLException for FieldCompletionException {
    fn throwable_cause(&self) -> Option<&Throwable> {
        self.cause.as_ref()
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
impl std::error::Error for NonNullableFieldWasNullException {}
impl CortenQLException for NonNullableFieldWasNullException {}

/// The concrete type of an object is not one that its field allows. The text is the message.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnresolvedTypeException(pub String);
impl fmt::Display for UnresolvedTypeException {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}
impl std::error::Error for UnresolvedTypeException {}
impl CortenQLException for UnresolvedTypeException {}
