//! [`CortenQL`]: a service that executes operations with the engines of its schemas.
use std::collections::BTreeSet;
use std::future::ready;
use std::sync::Arc;

use cortenql_engine::api::engine::Engine;
use cortenql_engine::api::engine_schema::EngineSchema;
use cortenql_engine::api::execution_input::ExecutionInput;
use cortenql_engine::api::execution_result::{
    EngineExecutionResult, ExecutionResult as EngineResult, IncrementalExecutionResult,
};
use cortenql_engine::api::graphql_error::GraphQLError;
use cortenql_engine::api::schema_id::SchemaId;
use cortenql_errors::throwable::{IllegalStateException, Throwable};
use futures_util::future::FutureExt;
use futures_util::stream::{self, BoxStream, StreamExt};

use crate::api::execution_result::{ExecutionResult, StandardResult};
use crate::builder::CortenQLBuilder;
use crate::engine_registry::EngineRegistry;
use crate::execution_result::{initial_result, standard_result, update_result};
use crate::http_response::{accepts_parts, HttpResponse};
use crate::schema_configuration::scopes_of;
use crate::schema_registry::SchemaNotFoundException;

/// A service with its schemas and engines. Cheap to clone.
///
/// Create it once at startup with [`CortenQL::builder`] and send all requests through it. Each request names the
/// schema it runs against with a `SchemaId`.
///
/// Upstream also has entry points for graphql-java, and runs requests on an executor that is
/// configured. Here they run wherever the caller polls them.
///
/// ```ignore
/// async fn create_cortenql() -> Result<CortenQL> {
///     let schema = SchemaConfiguration::from_sdl(include_str!("../schema.graphqls"));
///     let builder = CortenQL::builder().with_schema_configuration(schema);
///     builder.with_modules(load_modules([resolvers::module()?])?).build().await
/// }
///
/// async fn run(cortenql: &CortenQL, query: &str) -> Result<Map<String, Value>> {
///     let result = cortenql.execute(ExecutionInput::new(query), &SchemaId::Base).await?;
///     Ok(result.to_specification())
/// }
/// ```
#[derive(Clone)]
pub struct CortenQL {
    engine_registry: Arc<EngineRegistry>,
}
impl CortenQL {
    /// A service over engines that already exist. Services normally use [`builder`](Self::builder) instead.
    pub fn new(engine_registry: EngineRegistry) -> Self {
        Self { engine_registry: Arc::new(engine_registry) }
    }
    /// Starts the settings of a new service. See [`CortenQLBuilder`].
    pub fn builder() -> CortenQLBuilder {
        CortenQLBuilder::default()
    }
    /// The engines and schemas of the service.
    pub fn engine_registry(&self) -> &EngineRegistry {
        &self.engine_registry
    }
    /// The schema that requests with this ID run against, as clients see it.
    ///
    /// Fails with a [`SchemaNotFoundException`] if there is no such schema.
    pub fn schema(&self, id: &SchemaId) -> Result<EngineSchema, Throwable> {
        self.engine_registry.schemas().schema(id)
    }

    /// The engine, or the result for a request that asks for a schema that does not exist.
    fn engine(&self, id: &SchemaId) -> Result<Result<Arc<dyn Engine>, StandardResult>, Throwable> {
        match self.engine_registry.engine(id) {
            Err(error) if error.is::<SchemaNotFoundException>() => {
                let error = GraphQLError::new(format!("Schema not found for schemaId={id}"));
                Ok(Err(standard_result(EngineResult::from_errors(vec![error]))))
            }
            engine => engine.map(Ok),
        }
    }

    /// Executes an operation against the schema `schema_id` and waits for its complete result.
    ///
    /// Invalid operations and failed resolvers are not an `Err`: they are errors in the result, and a failed
    /// field is null in its data. The same holds for a `schema_id` that the service does not have. `Err` means
    /// that the engine itself failed. `@defer` has no effect here, and a subscription is an error, since there is
    /// only one result; use [`reactive_execute`](Self::reactive_execute) for these.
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
    pub async fn execute(
        &self,
        execution_input: ExecutionInput,
        schema_id: &SchemaId,
    ) -> Result<StandardResult, Throwable> {
        let engine = match self.engine(schema_id)? {
            Ok(engine) => engine,
            Err(not_found) => return Ok(not_found),
        };
        let result = engine.execute(execution_input, false).await?;
        match result {
            EngineExecutionResult::Complete(result) => {
                Ok(standard_result(EngineResult { is_data_present: true, ..result }))
            }
            EngineExecutionResult::Incremental(_) | EngineExecutionResult::Subscription(_) => {
                Err(IllegalStateException("Expected a standard execution result".into()).into())
            }
        }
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
    pub fn reactive_execute(
        &self,
        execution_input: ExecutionInput,
        schema_id: &SchemaId,
    ) -> BoxStream<'static, Result<ExecutionResult, Throwable>> {
        let (service, schema_id) = (self.clone(), schema_id.clone());
        let results = async move { service.execute_incrementally(execution_input, &schema_id).await };
        let results = results.map(|results| results.unwrap_or_else(|error| stream::once(ready(Err(error))).boxed()));
        stream::once(results).flatten().boxed()
    }

    /// Executes an operation and gives the response to send over HTTP. `accept` is the header `Accept` of the
    /// request.
    ///
    /// A client that accepts `multipart/mixed` gets the parts with `@defer` when they are ready. Any other client,
    /// and an operation without deferred parts, gets one JSON object as from [`execute`](Self::execute).
    ///
    /// Dropping the response cancels what is left of the execution. `Err` means that the engine failed before there
    /// was a result.
    ///
    /// With axum:
    ///
    /// ```ignore
    /// let accept = headers.get(header::ACCEPT).and_then(|accept| accept.to_str().ok());
    /// let response = cortenql.respond(input, &SchemaId::Base, accept).await?;
    /// ([(header::CONTENT_TYPE, response.content_type())], Body::from_stream(response)).into_response()
    /// ```
    pub async fn respond(
        &self,
        execution_input: ExecutionInput,
        schema_id: &SchemaId,
        accept: Option<&str>,
    ) -> Result<HttpResponse, Throwable> {
        if !accept.is_some_and(accepts_parts) {
            let result = self.execute(execution_input, schema_id).await?;
            return Ok(HttpResponse::json(&result.to_specification()));
        }
        let engine = match self.engine(schema_id)? {
            Ok(engine) => engine,
            Err(not_found) => return Ok(HttpResponse::json(&not_found.to_specification())),
        };
        Ok(match engine.execute(execution_input, true).await? {
            EngineExecutionResult::Complete(result) => {
                // Like `execute`, so that the header does not change the answer.
                HttpResponse::json(&EngineResult { is_data_present: true, ..result }.to_specification())
            }
            EngineExecutionResult::Incremental(result) => HttpResponse::parts(payloads(result)),
            EngineExecutionResult::Subscription(_) => {
                return Err(IllegalStateException("Expected a result that ends".into()).into())
            }
        })
    }

    /// The scopes that occur in `@scope` directives of the schema `schema_id`, without `*`. Fails if the service
    /// has no such schema.
    pub fn get_applied_scopes(&self, schema_id: &SchemaId) -> Result<BTreeSet<String>, Throwable> {
        Ok(scopes_of(&self.schema(schema_id)?))
    }

    /// Runs an operation with incremental delivery enabled. The stream has one standard result, the initial
    /// result and then each update, or the result of each event.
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
            EngineExecutionResult::Incremental(result) => payloads(result),
            EngineExecutionResult::Subscription(results) => {
                results.map(|result| Ok(ExecutionResult::Standard(standard_result(result?)))).boxed()
            }
        })
    }
}

/// The initial result, and then each update.
fn payloads(result: IncrementalExecutionResult) -> BoxStream<'static, Result<ExecutionResult, Throwable>> {
    let (initial, updates) = initial_result(result);
    let updates = updates.map(|update| Ok(ExecutionResult::Update(update_result(update?))));
    stream::once(ready(Ok(ExecutionResult::Initial(initial)))).chain(updates).boxed()
}
