//! A builder for the GraphQL errors that a `ResolverErrorBuilder` returns.
use cortenql_graphql::source_location::SourceLocation;
use serde_json::{Map, Value};

use crate::api::error_reporter::Metadata;
use crate::api::resolver_error::{GraphQLError, PathSegment};

/// Builds a [`GraphQLError`], usually inside a
/// [`ResolverErrorBuilder`](crate::api::resolver_error_builder::ResolverErrorBuilder).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ErrorBuilder {
    error: GraphQLError,
}
impl ErrorBuilder {
    /// Takes the path and the location from the metadata.
    pub fn from_metadata(metadata: &Metadata) -> Self {
        let mut builder = Self::default();
        builder.error.path = metadata.execution_path.clone();
        builder.error.locations = metadata.source_location.clone().map(|location| vec![location]);
        builder
    }
    /// Sets the message shown to clients.
    pub fn message(mut self, message: impl Into<String>) -> Self {
        self.error.message = message.into();
        self
    }
    /// Sets where in the response the error occurred, replacing any earlier path.
    pub fn path(mut self, path: Vec<PathSegment>) -> Self {
        self.error.path = Some(path);
        self
    }
    /// Replaces any earlier locations.
    pub fn location(self, location: SourceLocation) -> Self {
        self.locations(vec![location])
    }
    /// Replaces any earlier locations.
    pub fn locations(mut self, locations: Vec<SourceLocation>) -> Self {
        self.error.locations = Some(locations);
        self
    }
    /// Adds these entries to the extensions.
    pub fn extensions(mut self, extensions: Map<String, Value>) -> Self {
        self.error.extensions.extend(extensions);
        self
    }
    /// Adds one entry to the extensions.
    pub fn extension(mut self, key: impl Into<String>, value: impl Into<Value>) -> Self {
        self.error.extensions.insert(key.into(), value.into());
        self
    }
    /// The error with everything set so far. The message is empty if none was set.
    pub fn build(self) -> GraphQLError {
        self.error
    }
}
