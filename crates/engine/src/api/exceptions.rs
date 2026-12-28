//! Exceptions of the engine that others can meet, most with a message and an optional cause.
use std::fmt;

use cortenql_errors::errors_for_clients;
use cortenql_errors::throwable::{Kind, Throwable};

use crate::api::graphql_error::GraphQLError;

/// Defines an exception type with a message and an optional cause, and how it becomes a `Throwable`.
macro_rules! exception_with_cause {
    ($($(#[$doc:meta])* $name:ident,)*) => {
        $($(#[$doc])*
        #[derive(Debug, Clone)]
        pub struct $name {
            /// What went wrong.
            pub message: String,
            /// The failure that led to this one, if any.
            pub cause: Option<Throwable>,
        }
        impl $name {
            /// An exception with this message and cause.
            pub fn new(message: impl Into<String>, cause: Option<Throwable>) -> Self {
                Self { message: message.into(), cause }
            }
        }
        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str(&self.message)
            }
        }
        impl From<$name> for Throwable {
            fn from(error: $name) -> Self {
                let cause = error.cause.clone();
                Self::of_kind(Kind::Resolver, error, cause)
            }
        })*
    };
}
exception_with_cause! {
    /// The schema is malformed, so the server cannot start.
    GraphQLBuildError,
    /// A selection that a resolver asked for could not be planned or resolved.
    SubqueryExecutionException,
    /// One module could not be loaded. The engine logs it and loads the others.
    ModuleException,
}

impl GraphQLBuildError {
    /// A mistake that a check at the start of the service found.
    pub fn because(message: impl Into<String>) -> Self {
        Self::new(message, None)
    }
}

impl SubqueryExecutionException {
    /// The query plan for the selections could not be built. The message has the reason, since a response only shows
    /// the message.
    pub fn query_plan_build_failed(cause: Throwable) -> Self {
        Self::new(format!("Failed to build QueryPlan for subquery execution: {}", cause.client_message()), Some(cause))
    }
    /// A field of the selections could not be resolved. The message has the reason as well.
    pub fn field_resolution_failed(cause: Throwable) -> Self {
        Self::new(
            format!("Failed to resolve fields during subquery execution: {}", cause.client_message()),
            Some(cause),
        )
    }
    /// There is no running execution to join: the context has no execution handle, or the handle is not
    /// one of this engine.
    pub fn invalid_execution_handle() -> Self {
        Self::new("ExecutionHandle does not contain valid ExecutionParameters for subquery execution", None)
    }
}

/// A resolver read a field that has errors. A data failure, not a mistake in the code.
#[derive(Debug, Clone, PartialEq)]
pub struct FieldErrorsException {
    /// The errors of the field. The message joins their messages with `; `.
    pub errors: Vec<GraphQLError>,
}
impl fmt::Display for FieldErrorsException {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let messages: Vec<_> = self.errors.iter().map(|error| error.message.as_str()).collect();
        f.write_str(&messages.join("; "))
    }
}
errors_for_clients!(FieldErrorsException);
