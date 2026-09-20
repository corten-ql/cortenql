//! The failures of an execution, and how they become GraphQL errors.
use std::fmt;
use std::sync::Arc;

use vd_engine_api::graph_ql_error::{ErrorClassification, GraphQLError};
use vd_engine_api::result_path::ResultPath;
use vd_shared_errors::exceptions::TenantResolverException;
use vd_shared_errors::throwable::{IllegalArgumentException, Throwable, ViaductException};
use vd_shared_graphql::scalars::{CoercingException, CoercionStage};
use vd_shared_graphql::source_location::SourceLocation;

use crate::execution_step_info::ExecutionStepInfo;

macro_rules! exception_at_path {
    ($(#[$doc:meta])* $name:ident, $classification:literal, passthrough: $passthrough:literal) => {
        $(#[$doc])*
        #[derive(Debug, Clone)]
        pub struct $name {
            pub path: ResultPath,
            pub location: Option<SourceLocation>,
            pub cause: Throwable,
        }
        impl $name {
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
        impl ViaductException for $name {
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
    InternalEngineException, "VIADUCT_INTERNAL_ENGINE_EXCEPTION", passthrough: false
}
exception_at_path! {
    /// A failure of a data fetcher, usually a resolver.
    FieldFetchingException, "VIADUCT_FIELD_FETCHING_EXCEPTION", passthrough: true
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
fn illegal_argument(message: &str) -> Throwable {
    IllegalArgumentException(message.into()).into()
}

/// The exception below all those that only say that something was cancelled.
pub fn unwrap_concurrency_wrappers(exception: &Throwable) -> &Throwable {
    unwrap_exception(exception, &|e| e.is_cancellation())
}
/// The exception that a resolver actually failed with.
pub fn unwrap_exception_for_error(exception: &Throwable) -> &Throwable {
    unwrap_exception(exception, &|e| {
        e.is_cancellation() || e.is::<TenantResolverException>() || e.is::<FieldFetchingException>()
    })
}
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
    pub errors: Vec<GraphQLError>,
    pub cause: Option<Throwable>,
}
impl FieldCompletionException {
    /// Turns the cause into an error for the field at `path`.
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
fn serialize_failure(cause: &Throwable) -> Option<&CoercingException> {
    cause.downcast_ref().filter(|coercing: &&CoercingException| coercing.stage == CoercionStage::Serialize)
}
impl fmt::Display for FieldCompletionException {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.cause.iter().try_for_each(|cause| cause.fmt(f))
    }
}
impl std::error::Error for FieldCompletionException {}
impl ViaductException for FieldCompletionException {
    fn throwable_cause(&self) -> Option<&Throwable> {
        self.cause.as_ref()
    }
}

/// A field that cannot be null is null, so the object around it has to be null.
#[derive(Debug, Clone)]
pub struct NonNullableFieldWasNullException {
    pub step_info: Arc<ExecutionStepInfo>,
}
impl NonNullableFieldWasNullException {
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
impl ViaductException for NonNullableFieldWasNullException {}

/// The concrete type of an object is not one that its field allows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnresolvedTypeException(pub String);
impl fmt::Display for UnresolvedTypeException {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}
impl std::error::Error for UnresolvedTypeException {}
impl ViaductException for UnresolvedTypeException {}
