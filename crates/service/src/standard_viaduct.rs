use std::collections::BTreeSet;
use std::future::ready;
use std::sync::Arc;

use futures_util::future::{BoxFuture, FutureExt};
use futures_util::stream::{self, BoxStream, StreamExt};
use viaduct_engine::api::engine::Engine;
use viaduct_engine::api::engine_schema::EngineSchema;
use viaduct_engine::api::execution_input::ExecutionInput;
use viaduct_engine::api::execution_result::{EngineExecutionResult, ExecutionResult as EngineResult};
use viaduct_engine::api::graph_ql_error::GraphQLError;
use viaduct_engine::api::schema_id::SchemaId;
use viaduct_errors::throwable::{IllegalStateException, Throwable};

use crate::api::execution_result::{ExecutionResult, StandardResult};
use crate::api::viaduct::Viaduct;
use crate::builder::Builder;
use crate::engine_registry::EngineRegistry;
use crate::execution_result::{initial_result, standard_result, update_result};
use crate::schema_configuration::scopes_of;
use crate::schema_registry::SchemaNotFoundException;

/// A service with its schemas and engines. Cheap to clone.
///
/// Upstream also has entry points for graphql-java, and runs requests on an executor that is
/// configured. Here they run wherever the caller polls them.
#[derive(Clone)]
pub struct StandardViaduct {
    engine_registry: Arc<EngineRegistry>,
}
impl StandardViaduct {
    pub fn new(engine_registry: EngineRegistry) -> Self {
        Self { engine_registry: Arc::new(engine_registry) }
    }
    pub fn builder() -> Builder {
        Builder::default()
    }
    pub fn engine_registry(&self) -> &EngineRegistry {
        &self.engine_registry
    }
    /// Fails with a [`SchemaNotFoundException`] if there is no such schema.
    pub fn schema(&self, id: &SchemaId) -> Result<EngineSchema, Throwable> {
        self.engine_registry.schemas().schema(id)
    }

    /// The engine, or the result for a request that asks for a schema that does not exist.
    fn engine(&self, id: &SchemaId) -> Result<Result<Arc<dyn Engine>, Arc<dyn StandardResult>>, Throwable> {
        match self.engine_registry.engine(id) {
            Err(error) if error.is::<SchemaNotFoundException>() => {
                let error = GraphQLError::new(format!("Schema not found for schemaId={id}"));
                Ok(Err(standard_result(EngineResult::from_errors(vec![error]))))
            }
            engine => engine.map(Ok),
        }
    }

    async fn execute_completely(
        &self,
        input: ExecutionInput,
        id: &SchemaId,
    ) -> Result<Arc<dyn StandardResult>, Throwable> {
        let engine = match self.engine(id)? {
            Ok(engine) => engine,
            Err(not_found) => return Ok(not_found),
        };
        let result = engine.execute(input, false).await?;
        match result {
            EngineExecutionResult::Complete(result) => {
                Ok(standard_result(EngineResult { is_data_present: true, ..result }))
            }
            EngineExecutionResult::Incremental(_) => {
                Err(IllegalStateException("Expected a standard execution result".into()).into())
            }
        }
    }

    async fn execute_incrementally(
        &self,
        input: ExecutionInput,
        id: &SchemaId,
    ) -> Result<BoxStream<'static, Result<ExecutionResult, Throwable>>, Throwable> {
        let only = |result| stream::once(ready(Ok(result))).boxed();
        let engine = match self.engine(id)? {
            Ok(engine) => engine,
            Err(not_found) => return Ok(only(ExecutionResult::Standard(not_found))),
        };
        let result = engine.execute(input, true).await?;
        Ok(match result {
            EngineExecutionResult::Complete(result) => only(ExecutionResult::Standard(standard_result(result))),
            EngineExecutionResult::Incremental(result) => {
                let (initial, updates) = initial_result(result);
                let updates = updates.map(|update| Ok(ExecutionResult::Update(update_result(update?))));
                only(ExecutionResult::Initial(initial)).chain(updates).boxed()
            }
        })
    }
}
impl Viaduct for StandardViaduct {
    fn execute<'a>(
        &'a self,
        execution_input: ExecutionInput,
        schema_id: &'a SchemaId,
    ) -> BoxFuture<'a, Result<Arc<dyn StandardResult>, Throwable>> {
        self.execute_completely(execution_input, schema_id).boxed()
    }
    fn reactive_execute<'a>(
        &'a self,
        execution_input: ExecutionInput,
        schema_id: &'a SchemaId,
    ) -> BoxStream<'a, Result<ExecutionResult, Throwable>> {
        let results = self.execute_incrementally(execution_input, schema_id);
        let results = results.map(|results| results.unwrap_or_else(|error| stream::once(ready(Err(error))).boxed()));
        stream::once(results).flatten().boxed()
    }
    fn get_applied_scopes(&self, schema_id: &SchemaId) -> Result<BTreeSet<String>, Throwable> {
        Ok(scopes_of(&self.schema(schema_id)?))
    }
}
