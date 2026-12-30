//! Executes an operation: finds the plan, fetches the fields, and completes them into the response.
//!
//! Upstream: `ViaductExecutionStrategy` and `ExecuteRootSelectionSet`, with what graphql-java does before them.
//!
//! # Flow
//!
//! 1. The engine checks what the client sent, with `find_operation` and `checked_variables` for the operation and its
//!    variables. `execute` takes the `OperationRequest` that this gives, and opens a `RequestScope` (`request_scope`),
//!    which owns all background work of the request.
//! 2. The plan of the operation comes from the `QueryPlanCache`. Together with the request state
//!    (`context::RequestState`) it makes the root `ExecutionParameters` (`parameters`): an immutable value that
//!    says where the execution is. Going to a field, a list item or an object makes new parameters, and
//!    `step_info::ExecutionStepInfo` holds the path and type of that place.
//! 3. `collect_fields` finds the fields to execute on an object, from the selections of the plan, the
//!    variables and the `@defer` directives. Results are cached per execution.
//! 4. `field_resolver::fetch_object` fetches these fields: it calls the data fetcher of each one, starts the
//!    child plans that resolvers and checkers require, and stores every result in the `ObjectEngineResult`
//!    of the object (`object_engine_result`), one cell per field with a slot for the raw value and one for
//!    the access check. A fetched value becomes a `FieldResolutionResult` (`field_resolution_result`): a leaf,
//!    a list of cells, or a nested object result that is fetched in turn. Queries start the fields of an
//!    object together, mutations run them one after the other.
//! 5. `field_completer::complete_object` reads the same cells, normally when all of them are there. It checks values
//!    against the schema, applies access checks, records errors in the `ErrorAccumulator`
//!    (`error_accumulator`) and moves nulls up to the nearest nullable field. The outcome is the JSON of
//!    the response.
//! 6. With `@defer`, completion leaves `group::ExecutionGroupTask`s for the fields of other delivery
//!    groups. `runtime::incremental` runs them and delivers their results after the first one.
//!
//! # Other parts
//!
//! - `context` has the state of a request and the `StandardExecutionContext` that module code sees.
//! - `field_helpers` has steps that fetching and completing share, and the variables of child plans.
//! - `subscription` starts a subscription, and gives each of its events to an execution of its own.
//! - `introspection` answers `__schema`, `__type` and `__typename`.
pub(crate) mod collect_fields;
pub(crate) mod context;
pub(crate) mod error_accumulator;
pub(crate) mod field_completer;
pub(crate) mod field_helpers;
pub(crate) mod field_resolution_result;
pub(crate) mod field_resolver;
pub(crate) mod group;
pub(crate) mod introspection;
pub(crate) mod loaded_together;
pub(crate) mod needed_fields;
pub(crate) mod object_engine_result;
pub(crate) mod parameters;
pub(crate) mod plain_fields;
#[cfg(test)]
pub mod probe;
pub(crate) mod request_scope;
pub(crate) mod step_info;
pub(crate) mod subscription;
pub(crate) mod together;
pub(crate) mod variable_inliner;

use std::fmt;
use std::future::Future;
use std::sync::Arc;
use std::time::Duration;

use apollo_compiler::ast::{Definition, Document, OperationDefinition, OperationType};
use apollo_compiler::Node;
use cortenql_errors::error::Error;
use cortenql_errors::errors_for_clients;
use cortenql_graphql::parsed_selections::FragmentDefinitions;
use cortenql_graphql::validation::TOO_LARGE;
use cortenql_graphql::values_resolver::{
    check_variable_values, coerce_variable_values, InputMapDefinesTooManyFieldsError, InvalidVariableError, OneOfError,
};
use futures_util::future::{select, FutureExt};
use serde_json::Value as JsonValue;

use crate::api::engine_schema::EngineSchema;
use crate::api::engine_value::EngineValue;
use crate::api::execution_attribution::ExecutionAttribution;
use crate::api::execution_result::{EngineExecutionResult, ExecutionResult};
use crate::api::graphql_error::{ErrorClassification, GraphQLError};
use crate::api::JsonMap;
use crate::runtime::argument_size::{json_bytes, ArgumentSize};
use crate::runtime::execution::context::{Release, RequestState};
use crate::runtime::execution::field_completer::{complete_object, is_reported, CompletedValue};
use crate::runtime::execution::field_helpers::{collect_fields, internal_error};
use crate::runtime::execution::field_resolver::{fetch_object, ExecutionMode};
use crate::runtime::execution::group::Work;
use crate::runtime::execution::object_engine_result::ObjectEngineResult;
use crate::runtime::execution::parameters::{
    Constants, ExecutionOrigin, ExecutionParameters, OperationContext, PlanParameters,
};
use crate::runtime::execution::request_scope::RequestScope;
use crate::runtime::execution::step_info::ExecutionStepInfo;
use crate::runtime::incremental::defer::DeferMap;
use crate::runtime::incremental::delivery::{delivery, while_fetching, Delivery};
use crate::runtime::instrumentation::OperationCall;
use crate::runtime::query_plan::builder::{DocumentKey, Parameters};
use crate::runtime::query_plan::cache::QueryPlanCache;
use crate::runtime::query_plan::QueryPlan;
use crate::runtime::resolvers::error_handler::FieldErrorHandler;
use crate::runtime::value::{Outcome, Value};

/// An operation as the client sent it, with what its variables are checked against. The document is valid.
pub(crate) struct SentOperation<'a> {
    /// The text of the document.
    pub query: &'a str,
    /// The parsed document. It can have several operations.
    pub document: &'a Document,
    /// The operation of the document that is executed.
    pub definition: &'a OperationDefinition,
    /// The variables as the client sent them.
    pub variables: &'a JsonMap,
    /// The schema that the client sees.
    pub scoped_schema: &'a EngineSchema,
    /// The schema that the operation is executed against.
    pub active_schema: &'a EngineSchema,
    /// How many bytes of arguments an operation can have at most.
    pub max_argument_bytes: usize,
}

/// An operation without mistakes of the client: its document is valid for the active schema of the request, and its
/// variables are checked.
pub struct OperationRequest {
    /// The request that this operation is a part of. `execute` releases what it remembers at the end.
    pub request: Arc<RequestState>,
    /// The text of the document. Finds cached plans.
    pub query: Arc<str>,
    /// The parsed and validated document. It can have several operations.
    pub document: Arc<Document>,
    /// The operation of the document to execute.
    pub definition: Node<OperationDefinition>,
    /// The name of the operation that the client asked for. `None` or empty if the document has only one.
    pub operation_name: Option<String>,
    /// The variables that `checked_variables` gave.
    pub variables: Arc<JsonMap>,
    /// What the fields of the root type are read from if they have no resolver.
    pub root: EngineValue,
    /// Has the plan of the operation, or builds it.
    pub plan_cache: Arc<QueryPlanCache>,
    /// Turns the failures of data fetchers into errors of the response.
    pub error_handler: Arc<FieldErrorHandler>,
}

/// How many bytes of arguments every operation can have, however small it is.
const FREE_ARGUMENT_BYTES: usize = 1024 * 1024;
/// How many more bytes of arguments an operation can have for each byte that the client sent.
const ARGUMENT_BYTES_PER_BYTE: usize = 8;

/// Executes an operation and gives its result, which is complete or incremental.
///
/// A subscription without a field gives a complete result with one validation error and no data. Errors of fields are
/// in the result too. An `Err` is a mistake in the engine.
/// An operation that takes too long gives a complete result with that error, or a stream of updates that ends with it.
///
/// The work runs in its own `RequestScope` and must be called on a Tokio runtime. With `@defer`, the request
/// goes on after the first result. Its state is released when it ends, also if it is cancelled.
pub async fn execute(operation: OperationRequest) -> Outcome<EngineExecutionResult> {
    let release = Release { request: operation.request.clone() };
    let (delivery, delivered) = delivery();
    let timeout = operation.request.timeout;
    let request = async move {
        // The request goes on after the first result if parts are deferred.
        let _release = release;
        let name = operation.definition.name.clone();
        let work = RequestScope::run(|scope| execute_in_scope(scope, operation, delivery));
        within(timeout, name.as_deref(), work).await
    };
    match delivered.from_request(request.boxed()).await {
        // Nothing was delivered yet, so the client gets an ordinary result.
        Err(failure) if failure.is::<RequestTimeoutError>() => Ok(timeout_result()),
        result => result,
    }
}

/// The variables that the operation is executed with. The inner `Err` is a mistake of the client: the arguments are
/// too large, or a variable is wrong. The outer one is a mistake in the engine.
pub(crate) fn checked_variables(operation: &SentOperation) -> Outcome<Result<JsonMap, GraphQLError>> {
    let definition = operation.definition;
    let fragments = FragmentDefinitions::of_document(operation.document);
    let schema = operation.active_schema;
    // Before they are coerced, because that adds the default values.
    let sent_bytes = ArgumentSize::new(schema, &fragments, &JsonMap::new())
        .sent_variables(&definition.variables, operation.variables);
    if let Some(error) = excessive_arguments(operation, sent_bytes) {
        return Ok(Err(error));
    }
    let variables = match coerce_variables(operation) {
        Ok(variables) => variables,
        Err(failure) => return variable_error(&failure, operation.document, definition).map(Err).ok_or(failure),
    };
    let argument_bytes = schema.schema().root_operation(definition.operation_type).map_or(0, |root| {
        ArgumentSize::new(schema, &fragments, &variables).selections(root, &definition.selection_set)
    });
    if let Some(error) = excessive_arguments(operation, argument_bytes) {
        return Ok(Err(error));
    }
    Ok(Ok(variables))
}

/// The result of an operation that took too long. Its data is null and not left out, because that would say that the
/// operation never ran.
fn timeout_result() -> EngineExecutionResult {
    let error_type = ErrorClassification::EXECUTION_ABORTED;
    let error = GraphQLError { error_type, ..GraphQLError::new(REQUEST_TOO_LONG) };
    EngineExecutionResult::Complete(ExecutionResult::new(None, vec![error]))
}

const REQUEST_TOO_LONG: &str = "The request took too long.";

/// The request took longer than it may.
#[derive(Debug, Clone, Copy)]
struct RequestTimeoutError;
impl fmt::Display for RequestTimeoutError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(REQUEST_TOO_LONG)
    }
}
errors_for_clients!(RequestTimeoutError);

/// Stops the work of an operation when the time is over. Dropping the work cancels all of it.
///
/// This is also how a request ends whose resolvers wait for each other.
async fn within<T>(
    timeout: Option<Duration>,
    operation_name: Option<&str>,
    work: impl Future<Output = Outcome<T>>,
) -> Outcome<T> {
    let Some(timeout) = timeout else { return work.await };
    tokio::time::timeout(timeout, work).await.unwrap_or_else(|_| {
        let name = operation_name.unwrap_or("without a name");
        log::error!("The operation {name} was stopped, because it took longer than {timeout:?}");
        Err(RequestTimeoutError.into())
    })
}

/// The error for an operation whose arguments take too much memory: all of them, or first of all its variables.
///
/// Each object of a list, and each type that has the field, can need them again. So a small query is allowed less.
fn excessive_arguments(operation: &SentOperation, bytes: usize) -> Option<GraphQLError> {
    let sent = operation.query.len().saturating_add(json_bytes(operation.variables));
    let of_sent = sent.saturating_mul(ARGUMENT_BYTES_PER_BYTE).saturating_add(FREE_ARGUMENT_BYTES);
    let maximum = operation.max_argument_bytes.min(of_sent);
    (bytes > maximum)
        .then(|| GraphQLError { error_type: ErrorClassification::VALIDATION_ERROR, ..GraphQLError::new(TOO_LARGE) })
}

/// The variables of the operation, checked and with the default values of input fields filled in.
///
/// They have to fit the schema of the client, as the document does: it must not send an input field or an enum
/// value that it cannot see. The values are then made with the active schema, so that a resolver also gets the
/// default values that the client cannot see.
fn coerce_variables(operation: &SentOperation) -> Outcome<JsonMap> {
    let SentOperation { scoped_schema, active_schema, variables, .. } = operation;
    let definitions = || operation.definition.variables.iter().map(|variable| &**variable);
    if scoped_schema != active_schema {
        check_variable_values(scoped_schema.schema(), definitions(), variables)?;
    }
    coerce_variable_values(active_schema.schema(), definitions(), variables)
}

/// Executes the operation in `scope`. Gives the complete result, or `None` if parts of it are deferred:
/// then `delivery` got the first result and the later ones, and this returns when all are delivered.
///
/// Queries run their root fields together, mutations and subscriptions one after the other.
async fn execute_in_scope(
    scope: RequestScope,
    operation: OperationRequest,
    delivery: Delivery,
) -> Outcome<Option<ExecutionResult>> {
    let definition = &operation.definition.clone();
    let parameters = root_parameters(scope, operation)?;
    if let Some(error) = missing_subscription_field(&parameters, definition)? {
        return Ok(Some(ExecutionResult::from_errors(vec![error])));
    }
    let mode = match definition.operation_type {
        OperationType::Query => ExecutionMode::Normal,
        OperationType::Mutation | OperationType::Subscription => ExecutionMode::Serial,
    };
    let instrumentation = &parameters.request.instrumentation;
    let call = OperationCall { name: definition.name.as_deref(), operation_type: definition.operation_type };
    // What is left to do after the first result. Nothing, if the instrumentation answers without the operation.
    let mut rest = (Work::new(), Value::Ready(()));
    let execute = async {
        let RootResult { result, work, fetching } = execute_root_selection_set(&parameters, mode).await?;
        rest = (work, fetching);
        Ok(result)
    };
    let result = instrumentation.around_operation(call, execute.boxed()).await?;
    let (work, fetching) = rest;
    if work.is_empty() || result.data.is_none() {
        // Without data, the instrumentation refused the operation after it was executed. Nothing more is delivered.
        return Ok(Some(result));
    }
    let deliver = delivery.deliver(result, work, &parameters.constants.group_ids);
    while_fetching(fetching.wait(), deliver).await??;
    Ok(None)
}

/// The error for a subscription whose field is left out by `@skip` or `@include`, so that it has nothing to wait for.
/// Validation cannot see that if it depends on a variable. It refuses more than one field.
fn missing_subscription_field(
    parameters: &Arc<ExecutionParameters>,
    definition: &Node<OperationDefinition>,
) -> Outcome<Option<GraphQLError>> {
    if definition.operation_type != OperationType::Subscription {
        return Ok(None);
    }
    let object_type = parameters.current_object_engine_result.object_type();
    if !collect_fields(object_type, parameters)?.fields.is_empty() {
        return Ok(None);
    }
    let name = definition.name.as_ref().map(|name| name.as_str()).unwrap_or_default();
    let location = parameters.plan.query_plan.fragments.source.source_location(definition.location());
    Ok(Some(GraphQLError {
        locations: Some(location.into_iter().collect()),
        error_type: ErrorClassification::VALIDATION_ERROR,
        ..GraphQLError::new(format!("Subscription operation '{name}' must have exactly one root field"))
    }))
}

/// What executing the root selections gives.
struct RootResult {
    /// The first result.
    result: ExecutionResult,
    /// Deferred parts that are not in the result.
    work: Work,
    /// Done when all fields are fetched, also deferred ones.
    fetching: Value<()>,
}

/// Fetches the fields, and completes them when all are there or something failed. If parts can be
/// delivered, both go on at the same time. The data is null if a failure reached the root.
async fn execute_root_selection_set(parameters: &Arc<ExecutionParameters>, mode: ExecutionMode) -> Outcome<RootResult> {
    let fetching = {
        let parameters = parameters.clone();
        let scope = parameters.constants.scope.clone();
        scope.start(async move { fetch_object(&parameters, mode)?.wait().await })
    };
    if !parameters.constants.can_deliver_in_parts && !plain_fields::every_field_has_a_result(parameters) {
        // There is only one result, so it is made when every value is there. Completion then does not have to make a
        // future for each of them. After a failure it starts at once, since a null above can make the others needless.
        select(Box::pin(fetching.clone().wait()), Box::pin(parameters.request.first_failure())).await;
    }
    if let Some(step) = &parameters.request.subscription {
        let is_fetched = fetching.clone().wait().await.is_ok();
        if is_fetched && step.has_started() {
            // There is no event yet, so there is nothing to complete.
            return Ok(RootResult { result: ExecutionResult::new(None, vec![]), work: Work::new(), fetching });
        }
    }
    let completed = while_fetching(fetching.clone().wait(), complete_object(parameters)).await?;
    let (data, work) = match completed {
        Ok(CompletedValue { json: JsonValue::Object(data), work }) => (Some(data), work),
        Ok(_) => (None, Work::new()),
        Err(failure) if is_reported(&failure) => (None, Work::new()),
        Err(failure) => return Err(failure),
    };
    let errors = parameters.plan.error_accumulator.to_vec();
    Ok(RootResult { result: ExecutionResult::new(data, errors), work, fetching })
}

/// Builds the parameters that the execution starts with: the plan of the operation, the result objects of
/// the root type and of the query type (the same for a query), and the constants of the operation.
///
/// Fails if the schema lacks the root type, or if the plan cannot be built.
fn root_parameters(scope: RequestScope, operation: OperationRequest) -> Outcome<Arc<ExecutionParameters>> {
    let definition = &operation.definition;
    let coerced_variables = operation.variables.clone();
    let root_result = new_root_result(&operation.request, definition.operation_type)?;
    let query_result = match definition.operation_type {
        OperationType::Query => root_result.clone(),
        _ => new_root_result(&operation.request, OperationType::Query)?,
    };
    operation.request.add_result(&root_result);
    operation.request.add_result(&query_result);
    let query_plan = plan_of_operation(&operation)?;

    let request = operation.request;
    let constants = Constants {
        operation: Arc::new(OperationContext {
            operation_type: definition.operation_type,
            operation_name: definition.name.as_ref().map(ToString::to_string),
            coerced_variables: coerced_variables.clone(),
            propagates_nulls: !definition.directives.has("experimental_disableErrorPropagation"),
            root: operation.root.clone(),
        }),
        root_engine_result: root_result.clone(),
        scope,
        collect_fields: Arc::default(),
        collect_subfields: Arc::default(),
        group_ids: Arc::default(),
        can_deliver_in_parts: request.incremental_execution_enabled && query_plan.contains_defer_directive(),
        resolver_selections: Arc::default(),
        error_handler: operation.error_handler,
    };
    let selection_set = query_plan.selection_set.clone();
    let plan = PlanParameters {
        query_plan_index: query_plan.index(),
        is_from_client: true,
        coerced_variables,
        query_engine_result: query_result,
        error_accumulator: Arc::default(),
        attribution: query_plan.attribution.clone(),
        caller_override: None,
        needed_fields: Arc::default(),
        arguments: Arc::default(),
        for_call: None,
        operation_depth: 0,
        query_plan,
    };
    Ok(Arc::new(ExecutionParameters {
        constants: Arc::new(constants),
        request,
        step_info: ExecutionStepInfo::root(&root_result.object_type().name),
        current_object_engine_result: root_result,
        selection_set,
        plan: Arc::new(plan),
        is_from_resolver: false,
        source: operation.root,
        origin: ExecutionOrigin::Root,
        field: None,
        defer_usages: Arc::default(),
        defer_map: DeferMap::default(),
        is_child_plan: false,
    }))
}

/// An empty result for the root type of an operation. Fails if the schema does not have that type.
fn new_root_result(request: &RequestState, operation_type: OperationType) -> Outcome<ObjectEngineResult> {
    let schema = request.active_schema.schema();
    let object_type = schema.root_operation(operation_type).and_then(|root| schema.get_object(root)).cloned();
    let object_type =
        object_type.ok_or_else(|| internal_error(format!("Schema does not have a {operation_type} type")))?;
    Ok(ObjectEngineResult::new(object_type))
}

/// The plan of the operation, from the cache of the request.
fn plan_of_operation(operation: &OperationRequest) -> Outcome<Arc<QueryPlan>> {
    let request = &operation.request;
    let registry = request.dispatcher_registry.clone();
    let parameters = Parameters {
        client_schema: request.scoped_schema.clone(),
        dispatcher_registry: registry.clone(),
        ..Parameters::new(&operation.query, request.active_schema.clone(), registry)
    };
    let requested_name = operation.operation_name.clone().filter(|name| !name.is_empty());
    let key = requested_name.map(|name| DocumentKey::Operation(Some(name)));
    let attribution = ExecutionAttribution::from_operation(operation.definition.name.as_deref());
    let query_plan = operation.plan_cache.build(&parameters, &operation.document, key, Some(attribution))?;
    // Each place in the response points to the plan. With a copy for this request, threads that run the same plan do
    // not slow each other down by counting those pointers.
    Ok(Arc::new(QueryPlan::clone(&query_plan)))
}

/// The operation with this name, or the only one of the document if `name` is `None` or empty.
///
/// The `Err` is a validation error: no such operation, or no name although there are several.
/// graphql-java: `NodeUtil.getOperation`.
pub(crate) fn find_operation<'a>(
    document: &'a Document,
    name: Option<&str>,
) -> Result<&'a Node<OperationDefinition>, GraphQLError> {
    let error = |message: String| GraphQLError {
        locations: None,
        error_type: ErrorClassification::VALIDATION_ERROR,
        ..GraphQLError::new(message)
    };
    let operations: Vec<_> = document.definitions.iter().filter_map(Definition::as_operation_definition).collect();
    let name = name.filter(|name| !name.is_empty());
    if name.is_none() && operations.len() > 1 {
        return Err(error("Must provide operation name if query contains multiple operations.".into()));
    }

    let mut operations = operations.into_iter();
    let found = match name {
        Some(name) => operations.find(|operation| operation.name.as_ref().is_some_and(|own| own == name)),
        None => operations.next(),
    };
    found.ok_or_else(|| error(format!("Unknown operation named '{}'.", name.unwrap_or("null"))))
}

/// The error for the client if a variable is wrong, which is the client's mistake. It points at the
/// definition of the variable, except for a wrong `@oneOf` input or an unknown input field, as in
/// graphql-java. `None` for any other failure.
fn variable_error(failure: &Error, document: &Document, definition: &OperationDefinition) -> Option<GraphQLError> {
    if failure.is::<OneOfError>() || failure.is::<InputMapDefinesTooManyFieldsError>() {
        let error_type = ErrorClassification::VALIDATION_ERROR;
        return Some(GraphQLError { locations: None, error_type, ..GraphQLError::new(failure.to_string()) });
    }
    let invalid = failure.downcast_ref::<InvalidVariableError>()?;
    let variable = definition.variables.iter().find(|variable| variable.name == invalid.variable);
    let sources = FragmentDefinitions::of_document(document);
    let location = variable.and_then(|variable| sources.source_location(variable.location()));
    Some(GraphQLError {
        locations: Some(location.into_iter().collect()),
        error_type: ErrorClassification::VALIDATION_ERROR,
        ..GraphQLError::new(failure.to_string())
    })
}
