use std::fmt;

use vd_shared_errors::throwable::ViaductException;

use crate::source_location::SourceLocation;

/// A schema that uses `@scope` incorrectly.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SchemaScopeValidationError {
    pub message: String,
    pub location: Option<SourceLocation>,
    /// Kotlin: `DirectiveRetainedTypeScopeError`, a restricted type used by a directive.
    pub directive_retained_type: bool,
}

impl SchemaScopeValidationError {
    pub fn new(message: impl Into<String>, location: Option<SourceLocation>) -> Self {
        Self { message: message.into(), location, directive_retained_type: false }
    }

    pub fn directive_retained_type(type_name: &str, location: Option<SourceLocation>) -> Self {
        let message = format!(
            "Type {type_name} is used by a GraphQL directive and should \
             not have restricted scopes. Please use scope `*` for this type"
        );
        Self { message, location, directive_retained_type: true }
    }
}

impl fmt::Display for SchemaScopeValidationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} @ ", self.message)?;
        match &self.location {
            Some(l) => write!(f, "{}:{}:{}", l.source_name.as_deref().unwrap_or("null"), l.line, l.column),
            None => f.write_str("null:null:null"),
        }
    }
}
impl std::error::Error for SchemaScopeValidationError {}
impl ViaductException for SchemaScopeValidationError {}
