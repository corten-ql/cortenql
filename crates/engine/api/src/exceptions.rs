use std::fmt;

use vd_shared_errors::throwable::{Throwable, ViaductException};

macro_rules! exception_with_cause {
    ($($(#[$doc:meta])* $name:ident,)*) => {
        $($(#[$doc])*
        #[derive(Debug, Clone)]
        pub struct $name {
            pub message: String,
            pub cause: Option<Throwable>,
        }
        impl $name {
            pub fn new(message: impl Into<String>, cause: Option<Throwable>) -> Self {
                Self { message: message.into(), cause }
            }
        }
        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str(&self.message)
            }
        }
        impl std::error::Error for $name {}
        impl ViaductException for $name {
            fn throwable_cause(&self) -> Option<&Throwable> {
                self.cause.as_ref()
            }
        })*
    };
}
exception_with_cause! {
    /// The schema is malformed, so the server cannot start.
    GraphQLBuildError,
    /// A selection that a resolver asked for could not be planned or resolved.
    SubqueryExecutionException,
    /// One tenant module could not be loaded. The engine logs it and loads the others.
    TenantModuleException,
}

impl SubqueryExecutionException {
    pub fn query_plan_build_failed(cause: Throwable) -> Self {
        Self::new("Failed to build QueryPlan for subquery execution", Some(cause))
    }
    pub fn field_resolution_failed(cause: Throwable) -> Self {
        Self::new("Failed to resolve fields during subquery execution", Some(cause))
    }
    pub fn invalid_execution_handle() -> Self {
        Self::new("ExecutionHandle does not contain valid ExecutionParameters for subquery execution", None)
    }
}
