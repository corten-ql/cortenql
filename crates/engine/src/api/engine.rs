//! The engine as the service and module APIs see it: it executes operations, and selections for resolvers.
//!
//! `wiring::engine_impl` has the implementation. A resolver reaches its engine through the
//! `EngineExecutionContext`.
use cortenql_errors::throwable::Throwable;
use futures_util::future::BoxFuture;

use crate::api::engine_schema::EngineSchema;
use crate::api::execution_result::EngineExecutionResult;
use crate::api::ExecutionInput;

/// Executes GraphQL operations against a schema.
pub trait Engine: Send + Sync {
    /// The schema that clients of this engine see. Operations are validated against it.
    fn schema(&self) -> &EngineSchema;

    /// Executes an operation. With `incremental_execution`, there can be several results: parts marked with `@defer`
    /// can arrive later, and a subscription gives a result for each event.
    ///
    /// Otherwise there is one complete result, as if there were no `@defer`. That of a subscription is an error, and
    /// its resolver is not called.
    fn execute(
        &self,
        execution_input: ExecutionInput,
        incremental_execution: bool,
    ) -> BoxFuture<'_, Result<EngineExecutionResult, Throwable>>;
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
