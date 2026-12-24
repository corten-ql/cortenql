//! The input of an execution: the operation, its variables and the context of the request.
use std::any::Any;
use std::fmt;
use std::sync::Arc;

use cortenql_errors::throwable::{IllegalArgumentException, IllegalStateException, Throwable};
use serde_json::{Map, Value};

/// A value that the service attaches to a request, available to resolvers through their context.
pub type RequestContext = Arc<dyn Any + Send + Sync>;

/// What is needed to execute an operation. Create one with [`new`](Self::new) or the
/// [`builder`](Self::builder).
#[derive(Clone)]
pub struct ExecutionInput {
    operation_text: String,
    operation_name: Option<String>,
    operation_id: String,
    variables: Map<String, Value>,
    execution_id: String,
    request_context: Option<RequestContext>,
    partial_response: bool,
}

impl ExecutionInput {
    /// The common case: an operation without variables, name or context.
    pub fn new(operation_text: impl Into<String>) -> Self {
        let operation_text = operation_text.into();
        Self {
            operation_id: generate_operation_id(&operation_text, None),
            operation_text,
            operation_name: None,
            variables: Map::new(),
            execution_id: generate_execution_id(),
            request_context: None,
            partial_response: false,
        }
    }
    /// A builder, for inputs with variables, an operation name, ids or a request context.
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
    /// Identifies the operation in instrumentation.
    pub fn operation_id(&self) -> &str {
        &self.operation_id
    }
    /// The values of the variables of the operation, before coercion.
    pub fn variables(&self) -> &Map<String, Value> {
        &self.variables
    }
    /// Identifies this execution.
    pub fn execution_id(&self) -> &str {
        &self.execution_id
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
        f.debug_struct("ExecutionInput")
            .field("operation_name", &self.operation_name)
            .field("operation_id", &self.operation_id)
            .field("execution_id", &self.execution_id)
            .finish_non_exhaustive()
    }
}

/// Builds an [`ExecutionInput`]. Only the operation text is required.
#[derive(Clone, Default)]
pub struct Builder {
    operation_text: Option<String>,
    operation_name: Option<String>,
    operation_id: Option<String>,
    variables: Map<String, Value>,
    execution_id: Option<String>,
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
    /// Defaults to a hash of the text, plus the operation name if there is one.
    pub fn operation_id(mut self, operation_id: impl Into<String>) -> Self {
        self.operation_id = Some(operation_id.into());
        self
    }
    /// The values of the variables. Replaces any set earlier.
    pub fn variables(mut self, variables: Map<String, Value>) -> Self {
        self.variables = variables;
        self
    }
    /// Defaults to a random UUID.
    pub fn execution_id(mut self, execution_id: impl Into<String>) -> Self {
        self.execution_id = Some(execution_id.into());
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
    /// Fails with an `IllegalStateException` without an operation text, and with an
    /// `IllegalArgumentException` if the operation id or the execution id is blank.
    pub fn build(self) -> Result<ExecutionInput, Throwable> {
        let Some(operation_text) = self.operation_text else {
            return Err(IllegalStateException::new("operationText is required").into());
        };
        let operation_id =
            self.operation_id.unwrap_or_else(|| generate_operation_id(&operation_text, self.operation_name.as_deref()));
        let execution_id = self.execution_id.unwrap_or_else(generate_execution_id);
        for (name, id) in [("operationId", &operation_id), ("executionId", &execution_id)] {
            if id.trim().is_empty() {
                return Err(IllegalArgumentException(format!("{name} cannot be blank")).into());
            }
        }
        Ok(ExecutionInput {
            operation_text,
            operation_name: self.operation_name,
            operation_id,
            variables: self.variables,
            execution_id,
            request_context: self.request_context,
            partial_response: self.partial_response,
        })
    }
}

/// The hash of the text in hexadecimal, followed by `-name` if there is an operation name.
fn generate_operation_id(operation_text: &str, operation_name: Option<&str>) -> String {
    // `String.hashCode()` in signed hexadecimal, so ids match those of the Kotlin version.
    let hash =
        operation_text.encode_utf16().fold(0i32, |hash, unit| hash.wrapping_mul(31).wrapping_add(i32::from(unit)));
    let sign = if hash < 0 { "-" } else { "" };
    let hash = hash.unsigned_abs();
    match operation_name {
        Some(name) => format!("{sign}{hash:x}-{name}"),
        None => format!("{sign}{hash:x}"),
    }
}

/// A random UUID.
fn generate_execution_id() -> String {
    uuid::Uuid::new_v4().to_string()
}
