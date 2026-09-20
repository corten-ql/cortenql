//! The counterpart of graphql-java's `GraphQLError`, which has an error classification that
//! Viaduct's public error type does not show.
use std::borrow::Cow;
use std::fmt;

use serde_json::{json, Value};
use vd_shared_graphql::source_location::SourceLocation;

use crate::result_path::ResultPath;
use crate::JsonMap;

/// The kind of an error. Clients see it as the `classification` in the extensions of the error.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ErrorClassification(Cow<'static, str>);
impl ErrorClassification {
    pub const INVALID_SYNTAX: Self = Self::of("InvalidSyntax");
    pub const VALIDATION_ERROR: Self = Self::of("ValidationError");
    pub const DATA_FETCHING_EXCEPTION: Self = Self::of("DataFetchingException");
    pub const NULL_VALUE_IN_NON_NULLABLE_FIELD: Self = Self::of("NullValueInNonNullableField");
    pub const OPERATION_NOT_SUPPORTED: Self = Self::of("OperationNotSupported");
    pub const EXECUTION_ABORTED: Self = Self::of("ExecutionAborted");

    pub const fn of(name: &'static str) -> Self {
        Self(Cow::Borrowed(name))
    }
    pub fn new(name: impl Into<String>) -> Self {
        Self(Cow::Owned(name.into()))
    }
    pub fn as_str(&self) -> &str {
        &self.0
    }
}
impl fmt::Display for ErrorClassification {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct GraphQLError {
    pub message: String,
    /// Left out of the response if `None`, and an empty list if empty.
    pub locations: Option<Vec<SourceLocation>>,
    pub path: Option<ResultPath>,
    pub error_type: ErrorClassification,
    pub extensions: Option<JsonMap>,
}
impl GraphQLError {
    /// A data fetching error with an empty list of locations, the defaults of graphql-java.
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            locations: Some(Vec::new()),
            path: None,
            error_type: ErrorClassification::DATA_FETCHING_EXCEPTION,
            extensions: None,
        }
    }
    /// This error as it appears in a response.
    pub fn to_specification(&self) -> JsonMap {
        let mut result = JsonMap::new();
        result.insert("message".into(), self.message.as_str().into());
        if let Some(locations) = &self.locations {
            // Definitions supplied by the framework have no real location.
            let real = locations.iter().filter(|location| location.line >= 1 && location.column >= 1);
            let locations = real.map(|location| json!({ "line": location.line, "column": location.column }));
            result.insert("locations".into(), locations.collect());
        }
        if let Some(path) = &self.path {
            result.insert("path".into(), path.to_json());
        }
        let mut extensions = self.extensions.clone().unwrap_or_default();
        extensions.entry("classification").or_insert_with(|| self.error_type.as_str().into());
        result.insert("extensions".into(), extensions.into());
        result
    }
}

pub(crate) fn errors_to_json(errors: &[GraphQLError]) -> Value {
    errors.iter().map(|error| Value::Object(error.to_specification())).collect()
}
