//! Reporting of resolver errors, and the metadata that describes where an error occurred.
//!
//! The engine calls the [`ErrorReporter`] for every resolver failure, before a `ResolverErrorBuilder`
//! turns the failure into GraphQL errors.
use std::fmt;
use std::sync::Arc;

use cortenql_errors::throwable::Throwable;
use cortenql_graphql::source_location::SourceLocation;
use serde_json::{Map, Value};

use crate::api::execution_input::RequestContext;
use crate::api::resolver_error::PathSegment;

/// Receives errors that occur while resolvers run. Closures with this signature implement it.
pub trait ErrorReporter: Send + Sync {
    /// Called with the failure, a message that describes it, and where it occurred.
    fn report_resolver_error(&self, exception: &Throwable, error_message: &str, metadata: &Metadata);
}
impl<F> ErrorReporter for F
where
    F: Fn(&Throwable, &str, &Metadata) + Send + Sync,
{
    fn report_resolver_error(&self, exception: &Throwable, error_message: &str, metadata: &Metadata) {
        self(exception, error_message, metadata)
    }
}

/// Ignores all errors.
#[derive(Debug, Clone, Copy, Default)]
pub struct NoopErrorReporter;
impl ErrorReporter for NoopErrorReporter {
    fn report_resolver_error(&self, _: &Throwable, _: &str, _: &Metadata) {}
}

/// Where and how a resolver error occurred.
#[derive(Clone, Default)]
pub struct Metadata {
    /// The name of the field whose resolution failed.
    pub field_name: Option<String>,
    /// The type that the field belongs to.
    pub parent_type: Option<String>,
    /// The name of the operation, if it has one.
    pub operation_name: Option<String>,
    /// Whether the framework caused the error, rather than a tenant.
    pub is_framework_error: Option<bool>,
    /// The names of the resolvers involved.
    pub resolvers: Option<Vec<String>>,
    /// The path of the field in the response.
    pub execution_path: Option<Vec<PathSegment>>,
    /// Where in the query the field was requested.
    pub source_location: Option<SourceLocation>,
    /// The context that was passed in with the request.
    pub request_context: Option<RequestContext>,
    /// The component that the field definition belongs to.
    pub component_name: Option<String>,
    /// Whether this happened in a suboperation, such as the execution of a derived field
    /// provider. Some exceptions are fatal in one case but not the other.
    pub is_suboperation: bool,
}

impl Metadata {
    /// The fields that may be shown to clients as error extensions. The request context and the
    /// execution path are left out on purpose.
    pub fn to_extensions(&self) -> Map<String, Value> {
        let fields = [
            ("fieldName", self.field_name.clone()),
            ("parentType", self.parent_type.clone()),
            ("operationName", self.operation_name.clone()),
            ("isFrameworkError", self.is_framework_error.map(|b| b.to_string())),
            ("resolvers", self.resolvers.as_ref().map(|r| r.join(" > "))),
        ];
        fields.into_iter().filter_map(|(name, value)| Some((name.to_owned(), Value::String(value?)))).collect()
    }
}

/// Request contexts are equal only if they are the same object.
impl PartialEq for Metadata {
    fn eq(&self, other: &Self) -> bool {
        let same_context = match (&self.request_context, &other.request_context) {
            (Some(a), Some(b)) => Arc::ptr_eq(a, b),
            (None, None) => true,
            _ => false,
        };
        same_context
            && self.field_name == other.field_name
            && self.parent_type == other.parent_type
            && self.operation_name == other.operation_name
            && self.is_framework_error == other.is_framework_error
            && self.resolvers == other.resolvers
            && self.execution_path == other.execution_path
            && self.source_location == other.source_location
            && self.component_name == other.component_name
            && self.is_suboperation == other.is_suboperation
    }
}

impl fmt::Display for Metadata {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let fields = [
            self.field_name.clone(),
            self.parent_type.clone(),
            self.operation_name.clone(),
            self.is_framework_error.map(|b| b.to_string()),
            self.resolvers.as_ref().map(|r| format!("[{}]", r.join(", "))),
        ];
        let fields: Vec<String> = fields.into_iter().flatten().collect();
        write!(f, "{{{}}}", fields.join(", "))
    }
}
impl fmt::Debug for Metadata {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self, f)
    }
}
