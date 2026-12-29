//! The engine as the service and module APIs see it: it executes operations, and selections for resolvers.
//!
//! `wiring::standard_engine` has the implementation. A resolver reaches its engine through the
//! `EngineExecutionContext`.
use cortenql_errors::error::Error;
use futures_util::future::BoxFuture;

use crate::api::engine_schema::EngineSchema;
use crate::api::execution_result::EngineExecutionResult;
use crate::api::ExecutionInput;

/// Executes GraphQL operations. A service has one engine for all its schemas.
pub trait Engine: Send + Sync {
    /// Executes an operation for a client that sees `schema`. The operation is validated against it, so it cannot use what
    /// this schema does not have, and answers about the schema come from it.
    ///
    /// With `incremental_execution`, there can be several results: parts marked with `@defer` can arrive later,
    /// and a subscription gives a result for each event.
    ///
    /// Otherwise there is one complete result, as if there were no `@defer`. That of a subscription is an error, and
    /// its resolver is not called.
    fn execute<'a>(
        &'a self,
        schema: &'a EngineSchema,
        execution_input: ExecutionInput,
        incremental_execution: bool,
    ) -> BoxFuture<'a, Result<EngineExecutionResult, Error>>;
}

/// The root type that a resolver executes selections on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum OperationType {
    /// Selections on the query type.
    #[default]
    Query,
    /// Selections on the mutation type.
    Mutation,
}
