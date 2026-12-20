//! The GraphQL error that tenant code builds, and the segments of a response path.
//!
//! The engine keeps errors as `graphql_error::GraphQLError`, which adds a classification.
use std::fmt;

use cortenql_graphql::source_location::SourceLocation;
use serde_json::{Map, Value};

/// One step of a response path: a response name or a list index.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum PathSegment {
    /// The response name of a field: its alias, or its name.
    Key(String),
    /// The position of an item in a list.
    Index(usize),
}
impl fmt::Display for PathSegment {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Key(key) => f.write_str(key),
            Self::Index(index) => write!(f, "{index}"),
        }
    }
}
impl From<&str> for PathSegment {
    fn from(key: &str) -> Self {
        Self::Key(key.to_owned())
    }
}
impl From<String> for PathSegment {
    fn from(key: String) -> Self {
        Self::Key(key)
    }
}
impl From<usize> for PathSegment {
    fn from(index: usize) -> Self {
        Self::Index(index)
    }
}
impl From<&PathSegment> for Value {
    fn from(segment: &PathSegment) -> Self {
        match segment {
            PathSegment::Key(key) => key.as_str().into(),
            PathSegment::Index(index) => (*index).into(),
        }
    }
}

/// CortenQL's representation of a GraphQL error, for building custom error responses.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct GraphQLError {
    /// The message shown to clients.
    pub message: String,
    /// Where in the response the error occurred.
    pub path: Option<Vec<PathSegment>>,
    /// Where in the query the field was requested.
    pub locations: Option<Vec<SourceLocation>>,
    /// Additional error metadata, such as `localizedMessage`.
    pub extensions: Map<String, Value>,
}
impl GraphQLError {
    /// An error that has only a message.
    pub fn new(message: impl Into<String>) -> Self {
        Self { message: message.into(), ..Self::default() }
    }
}
