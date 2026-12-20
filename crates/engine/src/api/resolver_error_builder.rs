//! Lets a deployment decide how the failure of a resolver appears as GraphQL errors.
use cortenql_errors::throwable::Throwable;

use crate::api::error_reporter::Metadata;
use crate::api::resolver_error::GraphQLError;

/// Turns exceptions from resolvers into GraphQL errors. Closures with this signature implement it.
pub trait ResolverErrorBuilder: Send + Sync {
    /// `None` means that this builder does not handle the exception, so that the framework falls
    /// back to its default handling.
    fn exception_to_graph_ql_error(
        &self,
        throwable: &Throwable,
        error_metadata: &Metadata,
    ) -> Option<Vec<GraphQLError>>;
}
impl<F> ResolverErrorBuilder for F
where
    F: Fn(&Throwable, &Metadata) -> Option<Vec<GraphQLError>> + Send + Sync,
{
    fn exception_to_graph_ql_error(
        &self,
        throwable: &Throwable,
        error_metadata: &Metadata,
    ) -> Option<Vec<GraphQLError>> {
        self(throwable, error_metadata)
    }
}

/// Handles no exceptions.
#[derive(Debug, Clone, Copy, Default)]
pub struct NoopResolverErrorBuilder;
impl ResolverErrorBuilder for NoopResolverErrorBuilder {
    fn exception_to_graph_ql_error(&self, _: &Throwable, _: &Metadata) -> Option<Vec<GraphQLError>> {
        None
    }
}
