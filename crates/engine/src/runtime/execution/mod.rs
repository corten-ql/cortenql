//! Executes an operation: finds the plan, fetches the fields, and completes them into the response.
//!
//! Upstream: `ViaductExecutionStrategy` and `ExecuteRootSelectionSet`, with what graphql-java does before them.
//!
//! # Flow
//!
//! 1. `execute` takes an `OperationRequest`, picks the operation of the document and coerces its
//!    variables (`legacy_input_interceptor` accepts the looser values of older clients). It then opens a
//!    `RequestScope` (`request_scope`), which owns all background work of the request.
//! 2. The plan of the operation comes from the `QueryPlanFactory`. Together with the request state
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
//! - `context` has the state of a request and the `EngineExecutionContextImpl` that tenant code sees.
//! - `composite_local_context` carries context from a field to the fields below it.
//! - `field_helpers` has steps that fetching and completing share, and the variables of child plans.
//! - `subscription` starts a subscription, and gives each of its events to an execution of its own.
//! - `introspection` answers `__schema`, `__type` and `__typename`.
pub(crate) mod collect_fields;
pub(crate) mod composite_local_context;
pub(crate) mod context;
pub(crate) mod error_accumulator;
pub(crate) mod field_completer;
pub(crate) mod field_helpers;
pub(crate) mod field_resolution_result;
pub(crate) mod field_resolver;
pub(crate) mod group;
pub(crate) mod introspection;
pub(crate) mod legacy_input_interceptor;
pub(crate) mod object_engine_result;
pub(crate) mod parameters;
pub(crate) mod plain_fields;
pub(crate) mod request_scope;
pub(crate) mod step_info;
pub(crate) mod subscription;

use std::sync::Arc;

use apollo_compiler::ast::{Definition, Document, OperationDefinition, OperationType};
use apollo_compiler::Node;
use cortenql_errors::throwable::Throwable;
use cortenql_graphql::parsed_selections::FragmentDefinitions;
use cortenql_graphql::values_resolver::{
    coerce_variable_values, InputMapDefinesTooManyFieldsException, InvalidVariableException, OneOfException,
};
use futures_util::future::{select, FutureExt};
use serde_json::Value as JsonValue;

use crate::api::engine_schema::EngineSchema;
use crate::api::engine_value::EngineValue;
use crate::api::execution_attribution::ExecutionAttribution;
use crate::api::execution_result::{EngineExecutionResult, ExecutionResult};
use crate::api::graphql_error::{ErrorClassification, GraphQLError};
use crate::api::resolution_policy::ResolutionPolicy;
use crate::api::JsonMap;
use crate::runtime::execution::composite_local_context::CompositeLocalContext;
use crate::runtime::execution::context::{Release, RequestState};
use crate::runtime::execution::field_completer::{complete_object, CompletedValue};
use crate::runtime::execution::field_helpers::illegal_state;
use crate::runtime::execution::field_resolver::{fetch_object, ExecutionMode};
use crate::runtime::execution::group::{ExecutionGroupResult, Work};
use crate::runtime::execution::introspection::check_introspection;
use crate::runtime::execution::legacy_input_interceptor::legacy_input_interceptor;
use crate::runtime::execution::object_engine_result::ObjectEngineResult;
use crate::runtime::execution::parameters::{
    Constants, ExecutionOrigin, ExecutionParameters, OperationContext, PlanParameters,
};
use crate::runtime::execution::request_scope::RequestScope;
use crate::runtime::execution::step_info::ExecutionStepInfo;
use crate::runtime::incremental::defer::DeferMap;
use crate::runtime::incremental::delivery::{delivery, while_fetching, Delivery, Observing};
use crate::runtime::instrumentation::{completed, dispatched, Instrumentation};
use crate::runtime::query_plan::factory::{DocumentKey, Parameters, QueryPlanFactory};
use crate::runtime::query_plan::QueryPlan;
use crate::runtime::resolvers::exception_handler::DataFetcherExceptionHandler;
use crate::runtime::value::{Outcome, Value};

/// An operation that is valid for the active schema of the request.
pub struct OperationRequest {
    /// The request that this operation is a part of. `execute` releases what it remembers at the end.
    pub request: Arc<RequestState>,
    /// The text of the document. Finds cached plans.
    pub query: Arc<str>,
    /// The parsed and validated document. It can have several operations.
    pub document: Arc<Document>,
    /// Which operation of the document to execute. `None` or empty if the document has only one.
    pub operation_name: Option<String>,
    /// The variables as the client sent them, not coerced yet.
    pub variables: JsonMap,
    /// What the fields of the root type are read from if they have no resolver.
    pub root: EngineValue,
    /// The local context that the root fields start with.
    pub local_context: CompositeLocalContext,
    /// Whether `__schema` and `__type` at the root are refused with an error.
    pub is_introspection_disabled: bool,
    /// Whether the plan may come from, and go into, the cache of the plan factory.
    pub use_plan_cache: bool,
    /// Builds the plan of the operation.
    pub plan_factory: Arc<dyn QueryPlanFactory>,
    /// Observes the operation, its fields and its incremental results.
    pub instrumentation: Arc<dyn Instrumentation>,
    /// Turns the failures of data fetchers into errors of the response.
    pub exception_handler: Arc<dyn DataFetcherExceptionHandler>,
}

/// Executes an operation and gives its result, which is complete or incremental.
///
/// A missing or ambiguous operation and wrong variables give a complete result with one validation error and
/// no data. Errors of fields are in the result too. An `Err` is a mistake in the engine.
///
/// The work runs in its own `RequestScope` and must be called on a Tokio runtime. With `@defer`, the request
/// goes on after the first result. Its state is released when it ends, also if it is cancelled.
pub async fn execute(operation: OperationRequest) -> Outcome<EngineExecutionResult> {
    let release = Release(operation.request.clone());
    let failed = |error| Ok(EngineExecutionResult::Complete(ExecutionResult::from_errors(vec![error])));
    let definition = match find_operation(&operation.document, operation.operation_name.as_deref()) {
        Ok(definition) => definition.clone(),
        Err(error) => return failed(error),
    };
    let variables = match coerce_variables(&operation, &definition) {
        Ok(variables) => variables,
        Err(failure) => {
            return failed(variable_error(&failure, &operation.document, &definition).ok_or(failure)?);
        }
    };
    let (delivery, delivered) = delivery();
    let request = async move {
        // The request goes on after the first result if parts are deferred.
        let _release = release;
        let observing = Observing::default();
        let to_observe = observing.clone();
        let result = RequestScope::run(|scope| async move {
            execute_in(scope, operation, &definition, variables, delivery, &to_observe).await
        });
        let result = result.await;
        observing.completed(result.as_ref().err());
        result
    };
    delivered.from_request(request.boxed()).await
}

/// The variables of the operation, checked and with the default values of input fields filled in.
///
/// They have to fit the schema of the client, as the document does: it must not send an input field or an enum
/// value that it cannot see. The values are then made with the active schema, so that a resolver also gets the
/// default values of the fields that the client cannot see.
fn coerce_variables(operation: &OperationRequest, definition: &OperationDefinition) -> Outcome<JsonMap> {
    let RequestState { scoped_schema, active_schema, .. } = &*operation.request;
    let coerce = |schema: &EngineSchema| {
        let definitions = definition.variables.iter().map(|variable| &**variable);
        coerce_variable_values(schema.schema(), definitions, &operation.variables, Some(legacy_input_interceptor))
    };
    let variables = coerce(scoped_schema)?;
    if scoped_schema == active_schema {
        return Ok(variables);
    }
    coerce(active_schema)
}

/// Executes the operation in `scope`. Gives the complete result, or `None` if parts of it are deferred:
/// then `delivery` got the first result and the later ones, and this returns when all are delivered.
///
/// Queries run their root fields together, mutations and subscriptions one after the other.
async fn execute_in(
    scope: RequestScope,
    operation: OperationRequest,
    definition: &OperationDefinition,
    variables: JsonMap,
    delivery: Delivery,
    observing: &Observing,
) -> Outcome<Option<ExecutionResult>> {
    let is_introspection_disabled = operation.is_introspection_disabled;
    let parameters = root_parameters(scope, operation, definition, Arc::new(variables))?;
    if parameters.request.incremental_execution_enabled {
        // Results are delivered even if they cannot be observed.
        let observer = parameters.constants.instrumentation.begin_incremental_execution(&parameters);
        observing.start(observer.unwrap_or_default());
    }
    if let Some(error) = check_introspection(&parameters, is_introspection_disabled)? {
        let result = ExecutionResult::from_errors(vec![error]);
        observing.initial_result(&result, &[]);
        return Ok(Some(result));
    }
    let mode = match definition.operation_type {
        OperationType::Query => ExecutionMode::Normal,
        OperationType::Mutation | OperationType::Subscription => ExecutionMode::Serial,
    };
    let observation = parameters.constants.instrumentation.begin_execute_operation(&parameters)?;
    dispatched(&observation)?;
    let first = execute_root_selection_set(&parameters, mode).await;
    completed(&observation, first.as_ref().map(|first| &first.result))?;
    let RootResult { result, work, fetching } = first?;
    if work.is_empty() {
        observing.initial_result(&result, &[]);
        return Ok(Some(result));
    }
    let deliver = delivery.deliver(result, work, &parameters.constants.group_ids, observing);
    while_fetching(fetching.wait(), deliver).await??;
    Ok(None)
}

/// What executing the root selections gives.
struct RootResult {
    /// The first result, already instrumented if there is deferred work.
    result: ExecutionResult,
    /// Deferred parts that are not in the result.
    work: Work,
    /// Done when all fields are fetched, also deferred ones.
    fetching: Value<()>,
}

/// Fetches the fields, and completes them when all are there or something failed. If completion is observed or parts
/// can be delivered, both go on at the same time. The data is null if a failure reached the root.
async fn execute_root_selection_set(parameters: &Arc<ExecutionParameters>, mode: ExecutionMode) -> Outcome<RootResult> {
    let fetching = {
        let parameters = parameters.clone();
        let scope = parameters.scope().clone();
        scope.start(async move { fetch_object(&parameters, mode)?.wait().await })
    };
    if !parameters.constants.can_deliver_in_parts && !parameters.constants.instrumentation.observes_fields() {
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
    let completion = async { complete_object(parameters)?.wait().await };
    let completed = while_fetching(fetching.clone().wait(), completion).await?;
    let (data, work) = match completed {
        Ok(CompletedValue { json: JsonValue::Object(data), work }) => (Some(data), work),
        _ => (None, Work::new()),
    };
    let errors = parameters.plan.error_accumulator.to_vec();
    if work.is_empty() {
        return Ok(RootResult { result: ExecutionResult::new(data, errors), work, fetching });
    }
    let first = ExecutionGroupResult::new(data, errors, work).instrumented(parameters)?;
    Ok(RootResult { result: ExecutionResult::new(first.data, first.errors), work: first.work, fetching })
}

/// Builds the parameters that the execution starts with: the plan of the operation, the result objects of
/// the root type and of the query type (the same for a query), and the constants of the operation.
///
/// Fails if the schema lacks the root type, or if the plan cannot be built.
fn root_parameters(
    scope: RequestScope,
    operation: OperationRequest,
    definition: &OperationDefinition,
    coerced_variables: Arc<JsonMap>,
) -> Outcome<Arc<ExecutionParameters>> {
    let request = operation.request;
    let schema = request.active_schema.schema();
    let new_result = |operation_type| {
        let object_type = schema.root_operation(operation_type).and_then(|root| schema.get_object(root)).cloned();
        let object_type =
            object_type.ok_or_else(|| illegal_state(format!("Schema does not have a {operation_type} type")))?;
        Ok::<_, Throwable>(ObjectEngineResult::new(object_type, None))
    };
    let root_result = new_result(definition.operation_type)?;
    let query_result = match definition.operation_type {
        OperationType::Query => root_result.clone(),
        _ => new_result(OperationType::Query)?,
    };

    request.add_result(&root_result);
    request.add_result(&query_result);

    let operation_name = definition.name.as_ref().map(ToString::to_string);
    let attribution = ExecutionAttribution::from_operation(operation_name.as_deref());
    let registry = request.dispatcher_registry.clone();
    let plan_parameters = Parameters {
        dispatcher_registry: registry.clone(),
        ..Parameters::new(&operation.query, request.active_schema.clone(), registry)
    };
    let key = operation.operation_name.filter(|name| !name.is_empty()).map(|name| DocumentKey::Operation(Some(name)));
    let query_plan = operation.plan_factory.build(
        &plan_parameters,
        &operation.document,
        key,
        Some(attribution),
        operation.use_plan_cache,
    )?;
    // Each place in the response points to the plan. With a copy for this request, threads that run the same plan do
    // not slow each other down by counting those pointers.
    let query_plan = Arc::new(QueryPlan::clone(&query_plan));
    Ok(Arc::new(ExecutionParameters {
        constants: Arc::new(Constants {
            operation: Arc::new(OperationContext {
                operation_type: definition.operation_type,
                operation_name,
                coerced_variables: coerced_variables.clone(),
                propagates_nulls: !definition.directives.has("experimental_disableErrorPropagation"),
                local_context: operation.local_context.clone(),
                root: operation.root.clone(),
            }),
            root_engine_result: root_result.clone(),
            scope,
            collect_fields: Arc::default(),
            collect_subfields: Arc::default(),
            group_ids: Arc::default(),
            can_deliver_in_parts: request.incremental_execution_enabled && query_plan.contains_defer_directive(),
            key_tree_builders: Arc::default(),
            resolver_selections: Arc::default(),
            exception_handler: operation.exception_handler,
            instrumentation: operation.instrumentation,
        }),
        request,
        step_info: ExecutionStepInfo::root(&root_result.object_type().name),
        current_object_engine_result: root_result,
        selection_set: query_plan.selection_set.clone(),
        plan: Arc::new(PlanParameters {
            query_plan_index: query_plan.index(),
            coerced_variables,
            query_engine_result: query_result,
            error_accumulator: Arc::default(),
            attribution: query_plan.attribution.clone(),
            caller_override: None,
            query_plan,
        }),
        local_context: operation.local_context,
        source: operation.root,
        origin: ExecutionOrigin::Root,
        field: None,
        resolution_policy: ResolutionPolicy::Standard,
        mat_batch_depth: 0,
        defer_usages: Arc::default(),
        defer_map: DeferMap::default(),
        is_child_plan: false,
    }))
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
    let mut operations = document.definitions.iter().filter_map(Definition::as_operation_definition);
    let name = name.filter(|name| !name.is_empty());
    let found = match name {
        Some(name) => operations.find(|operation| operation.name.as_ref().is_some_and(|own| own == name)),
        None => {
            let first = operations.next();
            if operations.next().is_some() {
                let message = "Must provide operation name if query contains multiple operations.";
                return Err(error(message.into()));
            }
            first
        }
    };
    found.ok_or_else(|| error(format!("Unknown operation named '{}'.", name.unwrap_or("null"))))
}

/// The error for the client if a variable is wrong, which is the client's mistake. It points at the
/// definition of the variable, except for a wrong `@oneOf` input or an unknown input field, as in
/// graphql-java. `None` for any other failure.
fn variable_error(failure: &Throwable, document: &Document, definition: &OperationDefinition) -> Option<GraphQLError> {
    if failure.is::<OneOfException>() || failure.is::<InputMapDefinesTooManyFieldsException>() {
        let error_type = ErrorClassification::VALIDATION_ERROR;
        return Some(GraphQLError { locations: None, error_type, ..GraphQLError::new((**failure).to_string()) });
    }
    let invalid = failure.downcast_ref::<InvalidVariableException>()?;
    let variable = definition.variables.iter().find(|variable| variable.name == invalid.variable);
    let sources = FragmentDefinitions::of_document(document);
    let location = variable.and_then(|variable| sources.source_location(variable.location()));
    Some(GraphQLError {
        locations: Some(location.into_iter().collect()),
        error_type: ErrorClassification::VALIDATION_ERROR,
        ..GraphQLError::new((**failure).to_string())
    })
}
