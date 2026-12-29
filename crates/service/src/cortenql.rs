//! [`CortenQL`]: a service that executes operations with its engine and its schemas.
use std::collections::BTreeSet;
use std::future::ready;
use std::sync::Arc;

use cortenql_engine::api::engine::Engine;
use cortenql_engine::api::engine_schema::EngineSchema;
use cortenql_engine::api::execution_input::ExecutionInput;
use cortenql_engine::api::execution_result::{EngineExecutionResult, SubscriptionResults};
use cortenql_engine::api::schema_id::SchemaId;
use cortenql_errors::error::Error;
use cortenql_errors::types::InternalError;
use futures_util::future::FutureExt;
use futures_util::stream::{self, BoxStream, StreamExt};

use crate::api::execution_result::{ExecutionResult, OperationResult};
use crate::builder::CortenQLBuilder;
use crate::execution_result::{partial_result, standard_result};
use crate::schema_configuration::scopes_of;
use crate::schema_registry::SchemaRegistry;

/// A service: the engine with its schemas and resolvers. Cheap to clone.
///
/// Create it once at startup with [`CortenQL::builder`] and send all requests through it. Each request names the
/// schema it runs against with a `SchemaId`, and the engine finds it.
///
/// Upstream also has entry points for graphql-java, and runs requests on an executor that is
/// configured. Here they run wherever the caller polls them.
///
/// ```no_run
/// # use cortenql::prelude::*;
/// async fn create(schema: SchemaConfiguration, resolvers: Resolvers) -> Result<CortenQL> {
///     let builder = CortenQL::builder().with_schema_configuration(schema);
///     builder.with_modules(load_modules([resolvers])?).build().await
/// }
///
/// async fn run(cortenql: &CortenQL, query: &str) -> Result<serde_json::Map<String, serde_json::Value>> {
///     let result = cortenql.execute(ExecutionInput::new(query, SchemaId::Base)).await?;
///     Ok(result.to_specification())
/// }
/// ```
#[derive(Clone)]
pub struct CortenQL {
    engine: Arc<dyn Engine>,
}
impl CortenQL {
    /// A service over an engine that already exists. Services normally use [`builder`](Self::builder) instead.
    pub fn new(engine: Arc<dyn Engine>) -> Self {
        Self { engine }
    }
    /// Starts the settings of a new service. See [`CortenQLBuilder`].
    pub fn builder() -> CortenQLBuilder {
        CortenQLBuilder::default()
    }
    /// The engine, which executes the operations of all schemas.
    pub fn engine(&self) -> &Arc<dyn Engine> {
        &self.engine
    }
    /// The schemas of the service.
    pub fn schemas(&self) -> &Arc<SchemaRegistry> {
        self.engine.schemas()
    }
    /// The schema that requests with this ID run against, as clients see it.
    ///
    /// Fails with a [`SchemaNotFoundError`](crate::schema_registry::SchemaNotFoundError) if there is no such schema.
    pub fn schema(&self, id: &SchemaId) -> Result<EngineSchema, Error> {
        self.schemas().schema(id)
    }

    /// Executes an operation against the schema that the input names with its `SchemaId`.
    ///
    /// The result is complete, and `@defer` has no effect. If the input allows a
    /// [partial response](cortenql_engine::api::execution_input::Builder::partial_response), the result has what is not
    /// deferred, and [`into_payloads`](OperationResult::into_payloads) gives the rest when it is ready.
    ///
    /// A subscription also needs an input that allows a partial response, because it has a result for each event. See
    /// [`OperationResult::is_subscription`]. Otherwise its result is an error.
    ///
    /// Invalid operations and failed resolvers are not an `Err`: they are errors in the result, and a failed
    /// field is null in its data. An operation that was refused before it started has no data at all, see
    /// [`is_data_present`](OperationResult::is_data_present). The same holds for a
    /// schema that the service does not have. `Err` means that the engine itself failed.
    ///
    /// The future does nothing until it is polled, and runs wherever the caller polls it. To run it on another
    /// task or runtime, spawn the future there.
    ///
    /// ```no_run
    /// # use cortenql::prelude::*;
    /// # struct Request {
    /// #     query: String,
    /// #     variables: Option<serde_json::Map<String, serde_json::Value>>,
    /// #     operation_name: Option<String>,
    /// # }
    /// # async fn example(cortenql: CortenQL, request: Request) -> Result<()> {
    /// let mut input = ExecutionInput::builder()
    ///     .schema_id(SchemaId::Base)
    ///     .operation_text(request.query)
    ///     .variables(request.variables.unwrap_or_default());
    /// if let Some(name) = request.operation_name {
    ///     input = input.operation_name(name);
    /// }
    /// let result = cortenql.execute(input.build()?).await?;
    /// let response: serde_json::Map<String, serde_json::Value> = result.into_specification();
    /// # Ok(())
    /// # }
    /// ```
    pub async fn execute(&self, execution_input: ExecutionInput) -> Result<OperationResult, Error> {
        let may_be_partial = execution_input.partial_response();
        let result = self.engine.execute(execution_input, may_be_partial).await?;
        let is_complete = matches!(result, EngineExecutionResult::Complete(_));
        if !is_complete && !may_be_partial {
            return Err(InternalError::new("Expected a standard execution result").into());
        }
        Ok(match result {
            EngineExecutionResult::Complete(result) => OperationResult::complete(standard_result(result)),
            EngineExecutionResult::Incremental(result) => partial_result(result),
            EngineExecutionResult::Subscription(results) => OperationResult::subscription(each_event(results)),
        })
    }

    /// Yields either one standard result, or an initial result followed by its updates in
    /// delivery order, or a standard result for each event of a subscription. Nothing runs until the
    /// stream is polled, and dropping it cancels the execution.
    ///
    /// The stream borrows nothing, so it can outlive the call, such as in the body of an HTTP response.
    ///
    /// A subscription that cannot start gives one result with the errors. The next event is only taken when the
    /// result of the one before it was, and each is executed like a new request: it sees new data, and the access
    /// checks run again. The stream ends with the events, with the first of them that is an `Err`, or when the check
    /// of the subscription field refuses one.
    pub fn execute_stream(
        &self,
        execution_input: ExecutionInput,
    ) -> BoxStream<'static, Result<ExecutionResult, Error>> {
        let service = self.clone();
        let results = async move { service.execute_incrementally(execution_input).await };
        let results = results.map(|results| results.unwrap_or_else(|error| stream::once(ready(Err(error))).boxed()));
        stream::once(results).flatten().boxed()
    }

    /// The scopes that occur in `@scope` directives of the schema `schema_id`, without `*`. Fails if the service
    /// has no such schema.
    pub fn applied_scopes(&self, schema_id: &SchemaId) -> Result<BTreeSet<String>, Error> {
        Ok(scopes_of(&self.schema(schema_id)?))
    }

    /// Runs an operation with incremental delivery enabled. The stream has one standard result, the initial
    /// result and then each update, or the result of each event.
    async fn execute_incrementally(
        &self,
        input: ExecutionInput,
    ) -> Result<BoxStream<'static, Result<ExecutionResult, Error>>, Error> {
        let only = |result| stream::once(ready(Ok(result))).boxed();
        let result = self.engine.execute(input, true).await?;
        Ok(match result {
            EngineExecutionResult::Complete(result) => only(ExecutionResult::Standard(standard_result(result))),
            EngineExecutionResult::Incremental(result) => partial_result(result).into_payloads(),
            EngineExecutionResult::Subscription(results) => each_event(results),
        })
    }
}

/// The result of each event.
fn each_event(results: SubscriptionResults) -> BoxStream<'static, Result<ExecutionResult, Error>> {
    results.map(|result| Ok(ExecutionResult::Standard(standard_result(result?)))).boxed()
}
