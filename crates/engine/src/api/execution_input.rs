//! The input of an execution: the operation, its variables and the context of the request.
use std::any::Any;
use std::fmt;
use std::sync::Arc;

use cortenql_errors::throwable::{IllegalStateException, Throwable};
use serde_json::{Map, Value};

/// A value that the service attaches to a request, available to resolvers through their context.
pub type RequestContext = Arc<dyn Any + Send + Sync>;

/// What is needed to execute an operation. Create one with [`new`](Self::new) or the
/// [`builder`](Self::builder).
#[derive(Clone)]
pub struct ExecutionInput {
    operation_text: String,
    operation_name: Option<String>,
    variables: Map<String, Value>,
    request_context: Option<RequestContext>,
    partial_response: bool,
}

impl ExecutionInput {
    /// The common case: an operation without variables, name or context.
    pub fn new(operation_text: impl Into<String>) -> Self {
        Self {
            operation_text: operation_text.into(),
            operation_name: None,
            variables: Map::new(),
            request_context: None,
            partial_response: false,
        }
    }
    /// A builder, for inputs with variables, an operation name or a request context.
    pub fn builder() -> Builder {
        Builder::default()
    }
    /// The text of an executable document.
    pub fn operation_text(&self) -> &str {
        &self.operation_text
    }
    /// Which operation to run. Can be left out if the document has only one.
    pub fn operation_name(&self) -> Option<&str> {
        self.operation_name.as_deref()
    }
    /// The values of the variables of the operation, before coercion.
    pub fn variables(&self) -> &Map<String, Value> {
        &self.variables
    }
    /// The value that the service attached to the request, if any.
    pub fn request_context(&self) -> Option<&RequestContext> {
        self.request_context.as_ref()
    }
    /// Whether the result may be partial, with the parts under `@defer` or the events of a subscription coming later.
    pub fn partial_response(&self) -> bool {
        self.partial_response
    }
}

/// Leaves out the variables and the context, which may hold private data.
impl fmt::Debug for ExecutionInput {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ExecutionInput").field("operation_name", &self.operation_name).finish_non_exhaustive()
    }
}

/// Builds an [`ExecutionInput`]. Only the operation text is required.
#[derive(Clone, Default)]
pub struct Builder {
    operation_text: Option<String>,
    operation_name: Option<String>,
    variables: Map<String, Value>,
    request_context: Option<RequestContext>,
    partial_response: bool,
}
impl Builder {
    /// Required.
    pub fn operation_text(mut self, operation_text: impl Into<String>) -> Self {
        self.operation_text = Some(operation_text.into());
        self
    }
    /// Which operation of the document to run.
    pub fn operation_name(mut self, operation_name: impl Into<String>) -> Self {
        self.operation_name = Some(operation_name.into());
        self
    }
    /// The values of the variables. Replaces any set earlier.
    pub fn variables(mut self, variables: Map<String, Value>) -> Self {
        self.variables = variables;
        self
    }
    /// A value for the request that resolvers can read from their context.
    pub fn request_context(mut self, request_context: RequestContext) -> Self {
        self.request_context = Some(request_context);
        self
    }
    /// Whether the result may be partial, with the parts under `@defer` coming later. Turn this on if the client can
    /// read them. Defaults to false: `@defer` has no effect, a subscription is an error, and the result is complete.
    pub fn partial_response(mut self, partial_response: bool) -> Self {
        self.partial_response = partial_response;
        self
    }
    /// Fails with an `IllegalStateException` without an operation text.
    pub fn build(self) -> Result<ExecutionInput, Throwable> {
        let Some(operation_text) = self.operation_text else {
            return Err(IllegalStateException::new("operationText is required").into());
        };
        Ok(ExecutionInput {
            operation_text,
            operation_name: self.operation_name,
            variables: self.variables,
            request_context: self.request_context,
            partial_response: self.partial_response,
        })
    }
}
