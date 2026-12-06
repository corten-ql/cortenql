use std::collections::BTreeSet;
use std::sync::Arc;

use futures_util::future::BoxFuture;
use futures_util::stream::BoxStream;
use viaduct_engine::api::execution_input::ExecutionInput;
use viaduct_engine::api::schema_id::SchemaId;
use viaduct_errors::throwable::Throwable;

use crate::api::execution_result::{ExecutionResult, StandardResult};

/// The entry point for executing GraphQL operations. A service normally creates one at startup
/// and sends all requests through it.
pub trait Viaduct: Send + Sync {
    /// Executes an operation and waits for its complete result. To run it on another task or
    /// runtime, spawn the future there.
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

    /// The scopes applied to a schema. Fails if there is no such schema.
    fn get_applied_scopes(&self, schema_id: &SchemaId) -> Result<BTreeSet<String>, Throwable>;
}
