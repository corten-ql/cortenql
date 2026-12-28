//! The error reported when a schema uses `@scope` incorrectly.
//!
//! `scope_directive_parser` creates it while reading and checking `@scope` directives, and `scope_visitors`
//! while filtering a schema to a set of scopes.
use std::fmt;

use crate::source_location::SourceLocation;

/// A schema that uses `@scope` incorrectly.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SchemaScopeValidationError {
    /// What is wrong, without the location.
    pub message: String,
    /// Where the offending definition is, when known. `Display` prints `null:null:null` without it.
    pub location: Option<SourceLocation>,
}

impl SchemaScopeValidationError {
    /// The error with this message.
    pub fn new(message: impl Into<String>, location: Option<SourceLocation>) -> Self {
        Self { message: message.into(), location }
    }

    /// The error for `type_name` having restricted scopes although a directive definition uses it.
    pub fn directive_retained_type(type_name: &str, location: Option<SourceLocation>) -> Self {
        let message = format!(
            "Type {type_name} is used by a GraphQL directive and should \
             not have restricted scopes. Please use scope `*` for this type"
        );
        Self { message, location }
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
