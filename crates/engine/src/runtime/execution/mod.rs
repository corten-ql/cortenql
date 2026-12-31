//! Executes an operation: resolves the fields of its objects, and completes them into the response.
//!
//! Upstream: the second runtime of Viaduct (`runtime2`).
//!
//! # Flow
//!
//! 1. The engine checks what the client sent, with `find_operation` and `checked_variables` for the operation and its
//!    variables. `execute` takes the `OperationRequest` that this gives, and opens a `RequestScope` (`request_scope`),
//!    which owns all background work of the request.
//! 2. What is wanted of an object is a `Demand` (`demand`): the selections of the client, or of a resolver or an access
//!    check. For the type of the object, it gives the `ObjectPlan`, which has these fields and all that their resolvers
//!    and access checks require of the same object.
//! 3. `Object::add` (`object`) starts a demand on an object. Each field that is new gets a `Cell` for its value and the
//!    result of its access check. An active field, which has a resolver, runs as a task. All others are passive: one
//!    task reads them from what a resolver returned for the object (`resolve`). A value that is an object again gets
//!    the demand below the field right away.
//! 4. `complete` waits for the cells that the client asked for, applies the access checks, turns failures into errors
//!    (`error_accumulator`) and moves nulls up to the nearest nullable field. The outcome is the JSON of the response.
//! 5. With `@defer`, completion leaves `group::ExecutionGroupTask`s for the fields of other delivery groups.
//!    `runtime::incremental` runs them and delivers their results after the first one.
//!
//! # Other parts
//!
//! - `requirement` has what a resolver or a check requires, with its variables. `read` copies the values for it.
//! - `reference` loads nodes and root fields that a resolver returned as a reference.
//! - `wanted` finds what will be required of the query type, and `told` prints what a selective resolver is told of the fields below it.
//! - `operation` is the operation of the client, or one that a resolver starts within it (`nested`).
//! - `request` has the state of a request, and `context` what module code sees of it.
//! - `subscription` starts a subscription, and gives each of its events to an execution of its own.
//! - `introspection` answers `__schema`, `__type` and `__typename`.
pub(crate) mod check;
pub(crate) mod complete;
pub(crate) mod context;
pub(crate) mod demand;
pub(crate) mod error_accumulator;
pub(crate) mod group;
pub(crate) mod introspection;
pub(crate) mod nested;
pub(crate) mod object;
pub(crate) mod operation;
pub(crate) mod read;
pub(crate) mod reference;
pub(crate) mod request;
pub(crate) mod request_scope;
pub(crate) mod requirement;
pub(crate) mod resolve;
pub(crate) mod subscription;
pub(crate) mod told;
pub(crate) mod variable_inliner;
pub(crate) mod wanted;

use std::fmt;
use std::future::Future;
use std::sync::Arc;
use std::time::Duration;

use apollo_compiler::ast::{Definition, Document, OperationDefinition, OperationType, Selection};
use apollo_compiler::Node;
use cortenql_errors::error::Error;
use cortenql_errors::errors_for_clients;
use cortenql_errors::types::InternalError;
use cortenql_graphql::parsed_selections::FragmentDefinitions;
use cortenql_graphql::validation::TOO_LARGE;
use cortenql_graphql::values_resolver::{
    check_variable_values, coerce_variable_values, InputMapDefinesTooManyFieldsError, InvalidVariableError, OneOfError,
};
use futures_util::future::FutureExt;
use serde_json::Value as JsonValue;

use crate::api::engine_schema::EngineSchema;
use crate::api::execution_attribution::ExecutionAttribution;
use crate::api::execution_result::{EngineExecutionResult, ExecutionResult};
use crate::api::graphql_error::{ErrorClassification, GraphQLError};
use crate::api::result_path::ResultPath;
use crate::api::JsonMap;
use crate::runtime::argument_size::{json_bytes, ArgumentSize};
use crate::runtime::execution::complete::{is_reported, CompletedValue, Completion, ObjectInResponse};
use crate::runtime::execution::demand::{Asker, Demand, Origin, Part};
use crate::runtime::execution::group::Work;
use crate::runtime::execution::operation::Operation;
use crate::runtime::execution::request::{Release, RequestState};
use crate::runtime::execution::request_scope::RequestScope;
use crate::runtime::incremental::defer::{DeferMap, GroupIds};
use crate::runtime::incremental::delivery::{delivery, Delivery};
use crate::runtime::instrumentation::OperationCall;
use crate::runtime::select::directives_of;
use crate::runtime::value::Outcome;

/// A mistake in the engine.
pub(crate) fn internal_error(message: impl Into<String>) -> Error {
    InternalError::new(message).into()
}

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
    /// The parsed and validated document. It can have several operations.
    pub document: Arc<Document>,
    /// The operation of the document to execute.
    pub definition: Node<OperationDefinition>,
    /// The variables that `checked_variables` gave.
    pub variables: Arc<JsonMap>,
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
async fn execute_in_scope(
    scope: RequestScope,
    sent: OperationRequest,
    delivery: Delivery,
) -> Outcome<Option<ExecutionResult>> {
    let OperationRequest { request, document, definition, variables } = sent;
    let operation_type = definition.operation_type;
    let client_name = definition.name.as_ref().map(|name| name.as_str());
    let can_deliver_in_parts = request.incremental_execution_enabled && has_defer(&document);
    let propagates_nulls = !definition.directives.has("experimental_disableErrorPropagation");
    let operation = Operation::of_client(request.clone(), client_name.map(Arc::from), propagates_nulls, scope)?;
    let object = match operation_type {
        OperationType::Query => operation.query()?,
        _ => operation.new_root(operation_type, None)?,
    };
    let origin = Origin {
        asker: Asker::Client,
        fragments: Arc::new(FragmentDefinitions::of_document(&document)),
        variables: Some(variables),
        attribution: ExecutionAttribution::from_operation(client_name),
        caller: None,
        defers: can_deliver_in_parts,
    };
    let demand = Demand::new(vec![Part::root(definition.selection_set.clone(), Arc::new(origin))]);
    if operation_type == OperationType::Subscription
        && demand.response(&request, object.object_type())?.fields.is_empty()
    {
        return Ok(Some(ExecutionResult::from_errors(vec![missing_subscription_field(&document, &definition)])));
    }
    operation.expect(&demand, object.object_type())?;
    let completion = Completion {
        operation,
        operation_type,
        errors: Arc::default(),
        is_for_client: true,
        is_trial: false,
        can_deliver_in_parts,
    };
    let root = ObjectInResponse {
        object,
        demand,
        path: ResultPath::root(),
        defer_usages: Arc::default(),
        defer_map: DeferMap::default(),
    };
    // What is left to do after the first result. Nothing, if the instrumentation answers without the operation.
    let mut work = Work::new();
    let execute = async {
        let first = execute_root(&completion, &root).await?;
        work = first.work;
        Ok(first.result)
    };
    let call = OperationCall { name: client_name, operation_type };
    let result = request.instrumentation.around_operation(call, execute.boxed()).await?;
    if work.is_empty() || result.data.is_none() {
        // Without data, the instrumentation refused the operation after it was executed. Nothing more is delivered.
        return Ok(Some(result));
    }
    delivery.deliver(result, work, &GroupIds::default()).await?;
    Ok(None)
}

/// Whether a `@defer` is written anywhere in the document.
fn has_defer(document: &Document) -> bool {
    fn is_in(selections: &[Selection]) -> bool {
        selections.iter().any(|selection| {
            let below = match selection {
                Selection::Field(field) => &field.selection_set,
                Selection::InlineFragment(fragment) => &fragment.selection_set,
                Selection::FragmentSpread(_) => &Vec::new(),
            };
            directives_of(selection).has("defer") || is_in(below)
        })
    }
    document.definitions.iter().any(|definition| match definition {
        Definition::OperationDefinition(operation) => is_in(&operation.selection_set),
        Definition::FragmentDefinition(fragment) => is_in(&fragment.selection_set),
        _ => false,
    })
}

/// The error for a subscription whose field is left out by `@skip` or `@include`, so that it has nothing to wait for.
/// Validation cannot see that if it depends on a variable. It refuses more than one field.
fn missing_subscription_field(document: &Document, definition: &Node<OperationDefinition>) -> GraphQLError {
    let name = definition.name.as_ref().map(|name| name.as_str()).unwrap_or_default();
    let location = FragmentDefinitions::of_document(document).source_location(definition.location());
    GraphQLError {
        locations: Some(location.into_iter().collect()),
        error_type: ErrorClassification::VALIDATION_ERROR,
        ..GraphQLError::new(format!("Subscription operation '{name}' must have exactly one root field"))
    }
}

/// The first result, and the deferred parts that are not in it.
struct FirstResult {
    result: ExecutionResult,
    work: Work,
}

/// Starts to resolve the fields of the root object, and completes them. The data is null if a failure reached the root.
async fn execute_root(completion: &Completion, root: &ObjectInResponse) -> Outcome<FirstResult> {
    root.object.add(&root.demand)?;
    let request = &completion.operation.request;
    if let Some(step) = &request.subscription {
        for field in root.demand.response(request, root.object.object_type())?.fields.values() {
            root.object.cell(&field.key)?.value().await;
        }
        if step.has_started() {
            // There is no event yet, so there is nothing to complete.
            return Ok(FirstResult { result: ExecutionResult::new(None, vec![]), work: Work::new() });
        }
    }
    let (data, work) = match completion.complete_object(root).await {
        Ok(CompletedValue { json: JsonValue::Object(data), work }) => (Some(data), work),
        Ok(_) => (None, Work::new()),
        Err(failure) if is_reported(&failure) => (None, Work::new()),
        Err(failure) => return Err(failure),
    };
    Ok(FirstResult { result: ExecutionResult::new(data, completion.errors.to_vec()), work })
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
