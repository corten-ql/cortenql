//! Lets a deployment decide how the failure of a resolver appears as GraphQL errors.
use cortenql_errors::error::Error;

use crate::api::error_reporter::Metadata;
use crate::api::resolver_error::GraphQLError;

/// Turns errors from resolvers into GraphQL errors. Closures with this signature implement it.
pub trait ResolverErrorBuilder: Send + Sync {
    /// `None` means that this builder does not handle the error, so that the framework falls
    /// back to its default handling.
    fn to_graphql_errors(&self, error: &Error, error_metadata: &Metadata) -> Option<Vec<GraphQLError>>;
}
impl<F> ResolverErrorBuilder for F
where
    F: Fn(&Error, &Metadata) -> Option<Vec<GraphQLError>> + Send + Sync,
{
    fn to_graphql_errors(&self, error: &Error, error_metadata: &Metadata) -> Option<Vec<GraphQLError>> {
        self(error, error_metadata)
    }
}

/// Handles no errors.
#[derive(Debug, Clone, Copy, Default)]
pub struct NoopResolverErrorBuilder;
impl ResolverErrorBuilder for NoopResolverErrorBuilder {
    fn to_graphql_errors(&self, _: &Error, _: &Metadata) -> Option<Vec<GraphQLError>> {
        None
    }
}
