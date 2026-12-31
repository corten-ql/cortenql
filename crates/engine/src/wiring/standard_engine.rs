//! The engine: it takes an operation through parsing, validation and execution.
//!
//! The execution is in `runtime`. This module checks a request and prepares its state, and implements the `Engine` trait
//! of `api` on top of that.
use std::sync::Arc;

use apollo_compiler::ast::{Document, OperationDefinition, OperationType as RootType};
use apollo_compiler::Node;
use cortenql_errors::error::Error;
use futures_util::future::{BoxFuture, FutureExt};

use crate::api::engine::Engine;
use crate::api::engine_schema::{EngineSchema, FullSchema};
use crate::api::execution_result::{EngineExecutionResult, ExecutionResult};
use crate::api::graphql_error::GraphQLError;
use crate::api::{ExecutionInput, JsonMap};
use crate::runtime::execution::request::RequestState;
use crate::runtime::execution::subscription::SubscriptionStep;
use crate::runtime::execution::{checked_variables, execute, find_operation, OperationRequest, SentOperation};
use crate::runtime::instrumentation::chained::ChainedInstrumentation;
use crate::runtime::instrumentation::tagged_metric::TaggedMetricInstrumentation;
use crate::runtime::instrumentation::Instrumentation;
use crate::runtime::resolvers::dispatcher::DispatcherRegistry;
use crate::runtime::resolvers::error_handler::FieldErrorHandler;
use crate::wiring::document_cache::DocumentCache;
use crate::wiring::document_validation::{check_introspections, parse_and_validate};
use crate::wiring::engine_configuration::EngineConfiguration;
use crate::wiring::schema_registry::{SchemaNotFoundError, SchemaRegistry};

/// The result of an engine operation.
type Outcome<T> = Result<T, Error>;

/// The engine of a service. It has one for all schemas that clients can see. Cheap to clone.
#[derive(Clone)]
pub struct StandardEngine {
    shared: Arc<Shared>,
}

/// What the clones of an engine share.
struct Shared {
    /// The settings and hooks.
    config: EngineConfiguration,
    /// The resolvers and checkers of all modules.
    dispatcher_registry: Arc<DispatcherRegistry>,
    /// The valid documents that clients have sent.
    documents: DocumentCache,
    /// The schemas that clients see. Operations are validated against them.
    schemas: Arc<SchemaRegistry>,
    /// The schema that operations are executed against.
    full_schema: FullSchema,
    /// Turns the failure of a field into the errors of the response.
    error_handler: Arc<FieldErrorHandler>,
    /// The configured instrumentation, and in it the one for metrics if there is a meter registry.
    instrumentation: Arc<dyn Instrumentation>,
}

/// The operation of a request, ready to be executed: everything that the client sent is checked.
pub(super) struct Operation {
    /// The schema that the client sees. The document is valid for this one, and maybe not for others.
    schema: EngineSchema,
    /// The schema that the operation is executed against.
    active_schema: EngineSchema,
    document: Arc<Document>,
    /// The operation of the document that the client asked for.
    definition: Node<OperationDefinition>,
    /// The variables, with the default values of input fields filled in.
    variables: Arc<JsonMap>,
}

/// The operation of a valid document that the client asked for.
struct CheckedOperation {
    document: Arc<Document>,
    definition: Node<OperationDefinition>,
    /// Whether it asks about the schema.
    is_introspective: bool,
}

impl StandardEngine {
    /// Requests are executed against the full schema of `schemas`. It has everything, also what modules hide from
    /// others.
    ///
    /// If the configuration has a meter registry, the instrumentation for metrics runs within the configured one, so it
    /// does not measure that.
    pub fn new(
        schemas: Arc<SchemaRegistry>,
        config: EngineConfiguration,
        dispatcher_registry: Arc<DispatcherRegistry>,
    ) -> Self {
        let metrics = config.metrics_recorder.clone().map(|metrics_recorder| {
            let metrics: Arc<dyn Instrumentation> = Arc::new(TaggedMetricInstrumentation::new(metrics_recorder));
            metrics
        });
        let instrumentations = [config.instrumentation.clone()].into_iter().chain(metrics);
        let instrumentation = ChainedInstrumentation::of(instrumentations.collect());
        Self {
            shared: Arc::new(Shared {
                documents: DocumentCache::new(config.document_cache_bytes),
                error_handler: Arc::new(FieldErrorHandler {
                    error_reporter: config.resolver_error_reporter.clone(),
                    error_builder: config.resolver_error_builder.clone(),
                }),
                instrumentation,
                config,
                dispatcher_registry,
                full_schema: schemas.full_schema.clone(),
                schemas,
            }),
        }
    }

    /// Executes a request within the instrumentation.
    async fn execute_input(&self, input: ExecutionInput, is_incremental: bool) -> Outcome<EngineExecutionResult> {
        let instrumentation = self.instrumentation_for(&input)?;
        let execute = |input: ExecutionInput| {
            let instrumentation = &instrumentation;
            async move { self.execute_operation(&input, instrumentation, is_incremental).await }.boxed()
        };
        instrumentation.around_request(input, Box::new(execute)).await
    }

    /// The instrumentation for one execution of `input`.
    pub(super) fn instrumentation_for(&self, input: &ExecutionInput) -> Outcome<Arc<dyn Instrumentation>> {
        let shared = &self.shared.instrumentation;
        Ok(shared.for_request(input)?.unwrap_or_else(|| shared.clone()))
    }

    /// Executes the operation of a request. An operation that is not valid gives a result without `data`, and so does an
    /// unknown schema. So does a subscription, unless `is_incremental` says that the caller can take several results.
    async fn execute_operation(
        &self,
        input: &ExecutionInput,
        instrumentation: &Arc<dyn Instrumentation>,
        is_incremental: bool,
    ) -> Outcome<EngineExecutionResult> {
        let operation = match self.check_request(input, is_incremental)? {
            Ok(operation) => operation,
            Err(errors) => return Ok(refused(errors)),
        };
        if operation.definition.operation_type == RootType::Subscription {
            return self.start_subscription(input, instrumentation, operation).await;
        }
        self.execute_document(input, instrumentation, &operation, is_incremental, None).await
    }

    /// Checks everything that the client sent: the schema, the document, the name of the operation, whether it may be a
    /// subscription, and the variables. After this, a request only fails while it is executed.
    ///
    /// The inner `Err` has the mistakes of the client. The outer one is a mistake in the engine.
    fn check_request(
        &self,
        input: &ExecutionInput,
        is_incremental: bool,
    ) -> Outcome<Result<Operation, Vec<GraphQLError>>> {
        let schema = match self.shared.schemas.schema(&input.schema_id) {
            Ok(schema) => schema,
            Err(error) if error.is::<SchemaNotFoundError>() => {
                let message = format!("Schema not found for schemaId={}", input.schema_id);
                return Ok(Err(vec![GraphQLError::new(message)]));
            }
            Err(error) => return Err(error),
        };
        let CheckedOperation { document, definition, is_introspective } = match self.check_document(&schema, input) {
            Ok(operation) => operation,
            Err(errors) => return Ok(Err(errors)),
        };
        if definition.operation_type == RootType::Subscription && !is_incremental {
            let message = "This is a subscription, and only one result can be returned here";
            return Ok(Err(vec![GraphQLError::new(message)]));
        }
        // Questions about the schema get the answers that this client may see.
        let active_schema = if is_introspective { schema.clone() } else { (*self.shared.full_schema).clone() };
        let variables = checked_variables(&SentOperation {
            query: &input.operation_text,
            document: &document,
            definition: &definition,
            variables: &input.variables,
            scoped_schema: &schema,
            active_schema: &active_schema,
            max_argument_bytes: self.shared.config.query_limits.max_argument_bytes,
        })?;
        let variables = match variables {
            Ok(variables) => Arc::new(variables),
            Err(error) => return Ok(Err(vec![error])),
        };
        Ok(Ok(Operation { schema, active_schema, document, definition, variables }))
    }

    /// The document of a request, from the cache if it is there, and its operation that the client asked for. The
    /// `Err` has all syntax errors and validation errors, and the one for introspection that is not allowed.
    fn check_document(
        &self,
        schema: &EngineSchema,
        input: &ExecutionInput,
    ) -> Result<CheckedOperation, Vec<GraphQLError>> {
        let shared = &self.shared;
        let text = &input.operation_text;
        let prepare = || parse_and_validate(schema, &shared.config.query_limits, text);
        let prepared = shared.documents.get_or_prepare(schema, text, prepare);
        let mut errors = prepared.errors.to_vec();
        let Some(document) = prepared.document else { return Err(errors) };
        let definition = match find_operation(&document, input.operation_name.as_deref()) {
            Ok(definition) => definition.clone(),
            // The mistakes in the document come first.
            Err(error) if errors.is_empty() => return Err(vec![error]),
            Err(_) => return Err(errors),
        };
        let (is_introspective, introspection_error) = check_introspections(&document, &definition);
        errors.extend(introspection_error);
        if !errors.is_empty() {
            return Err(errors);
        }
        Ok(CheckedOperation { document, definition, is_introspective })
    }

    /// Executes an operation that is checked. `subscription` says what to do if it is a subscription.
    pub(super) async fn execute_document(
        &self,
        input: &ExecutionInput,
        instrumentation: &Arc<dyn Instrumentation>,
        operation: &Operation,
        is_incremental: bool,
        subscription: Option<Arc<SubscriptionStep>>,
    ) -> Outcome<EngineExecutionResult> {
        execute(OperationRequest {
            request: self.request_state(input, instrumentation, operation, is_incremental, subscription),
            document: operation.document.clone(),
            definition: operation.definition.clone(),
            variables: operation.variables.clone(),
        })
        .await
    }

    /// The state that all parts of one request share.
    fn request_state(
        &self,
        input: &ExecutionInput,
        instrumentation: &Arc<dyn Instrumentation>,
        operation: &Operation,
        incremental_execution_enabled: bool,
        subscription: Option<Arc<SubscriptionStep>>,
    ) -> Arc<RequestState> {
        let Shared { config, dispatcher_registry, full_schema, error_handler, .. } = &*self.shared;
        Arc::new(RequestState {
            full_schema: full_schema.clone(),
            scoped_schema: operation.schema.clone(),
            active_schema: operation.active_schema.clone(),
            request_context: input.request_context.clone(),
            dispatcher_registry: dispatcher_registry.clone(),
            instrumentation: instrumentation.clone(),
            error_handler: error_handler.clone(),
            missing_field_reporter: config.resolver_error_reporter.clone(),
            missing_field_errors_enabled: config.missing_field_errors_enabled,
            error_details_enabled: config.error_details_enabled,
            incremental_execution_enabled,
            subscription,
            max_argument_bytes: config.query_limits.max_argument_bytes,
            timeout: config.request_timeout,
            global_id_codec: config.global_id_codec.clone(),
            memory: Default::default(),
        })
    }
}

/// The result of a request that was not executed.
fn refused(errors: Vec<GraphQLError>) -> EngineExecutionResult {
    EngineExecutionResult::Complete(ExecutionResult::from_errors(errors))
}

impl Engine for StandardEngine {
    fn schemas(&self) -> &Arc<SchemaRegistry> {
        &self.shared.schemas
    }
    fn execute(
        &self,
        execution_input: ExecutionInput,
        incremental_execution: bool,
    ) -> BoxFuture<'_, Outcome<EngineExecutionResult>> {
        self.execute_input(execution_input, incremental_execution).boxed()
    }
}
