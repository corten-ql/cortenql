//! The [`CortenQLService`] trait: how a service executes operations.
use std::collections::BTreeSet;
use std::sync::Arc;

use cortenql_engine::api::execution_input::ExecutionInput;
use cortenql_engine::api::schema_id::SchemaId;
use cortenql_errors::throwable::Throwable;
use futures_util::future::BoxFuture;
use futures_util::stream::BoxStream;

use crate::api::execution_result::{ExecutionResult, StandardResult};

/// The entry point for executing GraphQL operations. A service normally creates one at startup
/// and sends all requests through it.
///
/// `CortenQL` implements it. The trait must be in scope to call its methods.
pub trait CortenQLService: Send + Sync {
    /// Executes an operation against the schema `schema_id` and waits for its complete result.
    ///
    /// Invalid operations and failed resolvers are not an `Err`: they are errors in the result, and a failed
    /// field is null in its data. The same holds for a `schema_id` that the service does not have. `Err` means
    /// that the engine itself failed. `@defer` has no effect here; use
    /// [`reactive_execute`](Self::reactive_execute) for incremental results.
    ///
    /// The future does nothing until it is polled, and runs wherever the caller polls it. To run it on another
    /// task or runtime, spawn the future there.
    ///
    /// ```ignore
    /// let mut input =
    ///     ExecutionInput::builder().operation_text(request.query).variables(request.variables.unwrap_or_default());
    /// if let Some(name) = request.operation_name {
    ///     input = input.operation_name(name);
    /// }
    /// let result = cortenql.execute(input.build()?, &SchemaId::Base).await?;
    /// let response: serde_json::Map<String, serde_json::Value> = result.to_specification();
    /// ```
    fn execute<'a>(
        &'a self,
        execution_input: ExecutionInput,
        schema_id: &'a SchemaId,
    ) -> BoxFuture<'a, Result<Arc<dyn StandardResult>, Throwable>>;

    /// Yields either one standard result, or an initial result followed by its updates in
    /// delivery order. Nothing runs until the stream is polled, and dropping it cancels the
    /// execution.
    fn reactive_execute<'a>(
        &'a self,
        execution_input: ExecutionInput,
        schema_id: &'a SchemaId,
    ) -> BoxStream<'a, Result<ExecutionResult, Throwable>>;

    /// The scopes that occur in `@scope` directives of the schema `schema_id`, without `*`. Fails if the service
    /// has no such schema.
    fn get_applied_scopes(&self, schema_id: &SchemaId) -> Result<BTreeSet<String>, Throwable>;
}
