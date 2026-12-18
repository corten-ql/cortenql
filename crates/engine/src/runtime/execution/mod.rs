//! Executes an operation. Upstream: `ViaductExecutionStrategy` and `ExecuteRootSelectionSet`, with
//! what graphql-java does before them.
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
pub(crate) mod request_scope;
mod shadow;
pub(crate) mod step_info;

use std::future::IntoFuture;
use std::sync::Arc;

use apollo_compiler::ast::{Definition, Document, OperationDefinition, OperationType};
use apollo_compiler::Node;
use futures_util::future::FutureExt;
use serde_json::Value as JsonValue;
use viaduct_errors::throwable::Throwable;
use viaduct_graphql::parsed_selections::FragmentDefinitions;
use viaduct_graphql::values_resolver::{coerce_variable_values, InvalidVariableException};

use crate::api::engine_value::EngineValue;
use crate::api::execution_attribution::ExecutionAttribution;
use crate::api::execution_result::{EngineExecutionResult, ExecutionResult};
use crate::api::graph_ql_error::{ErrorClassification, GraphQLError};
use crate::api::resolution_policy::ResolutionPolicy;
use crate::api::JsonMap;
use crate::deferred::deferred::{Deferred, Outcome};
use crate::runtime::execution::composite_local_context::CompositeLocalContext;
use crate::runtime::resolvers::exception_handler::DataFetcherExceptionHandler;
use crate::runtime::incremental::defer::DeferMap;
use crate::runtime::execution::context::{Release, RequestState};
use crate::runtime::execution::group::{ExecutionGroupResult, Work};
use crate::runtime::execution::parameters::{Constants, ExecutionOrigin, ExecutionParameters, OperationContext};
use crate::runtime::execution::step_info::ExecutionStepInfo;
use crate::runtime::execution::field_completer::{complete_object, CompletedValue};
use crate::runtime::execution::field_helpers::illegal_state;
use crate::runtime::execution::field_resolver::{fetch_object, ExecutionMode};
use crate::runtime::incremental::delivery::{delivery, while_fetching, Delivery, Observing};
use crate::runtime::instrumentation::{completed, dispatched, Instrumentation};
use crate::runtime::execution::introspection::check_introspection;
use crate::runtime::execution::legacy_input_interceptor::legacy_input_interceptor;
use crate::runtime::execution::object_engine_result::ObjectEngineResult;
use crate::runtime::query_plan::factory::{DocumentKey, Parameters, QueryPlanFactory};
use crate::runtime::execution::request_scope::RequestScope;

/// An operation that is valid for the active schema of the request.
pub struct OperationRequest {
    pub request: Arc<RequestState>,
    /// The text of the document. Finds cached plans.
    pub query: Arc<str>,
    pub document: Arc<Document>,
    pub operation_name: Option<String>,
    /// Not coerced yet.
    pub variables: JsonMap,
    /// What the fields of the root type are read from if they have no resolver.
    pub root: EngineValue,
    pub local_context: CompositeLocalContext,
    pub is_introspection_disabled: bool,
    pub use_plan_cache: bool,
    pub plan_factory: Arc<dyn QueryPlanFactory>,
    pub instrumentation: Arc<dyn Instrumentation>,
    pub exception_handler: Arc<dyn DataFetcherExceptionHandler>,
}


/// Errors of fields and variables are in the result. An `Err` is a mistake in the engine.
pub async fn execute(operation: OperationRequest) -> Outcome<EngineExecutionResult> {
    let release = Release(operation.request.clone());
    let failed = |error| Ok(EngineExecutionResult::Complete(ExecutionResult::from_errors(vec![error])));
    let definition = match find_operation(&operation.document, operation.operation_name.as_deref()) {
        Ok(definition) => definition.clone(),
        Err(error) => return failed(error),
    };
    let schema = operation.request.active_schema.schema();
    let variable_definitions = definition.variables.iter().map(|variable| &**variable);
    let variables =
        coerce_variable_values(schema, variable_definitions, &operation.variables, Some(legacy_input_interceptor));
    let variables = match variables {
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

/// Gives the complete result, or `None` if parts of it are delivered.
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
    while_fetching(fetching.into_future(), deliver).await??;
    Ok(None)
}

struct RootResult {
    result: ExecutionResult,
    /// Deferred parts that are not in the result.
    work: Work,
    /// Done when all fields are fetched, also deferred ones.
    fetching: Deferred<()>,
}

/// Fetches and completes the fields at the same time. The data is null if a failure reached the root.
async fn execute_root_selection_set(
    parameters: &Arc<ExecutionParameters>,
    mode: ExecutionMode,
) -> Outcome<RootResult> {
    let fetching = {
        let parameters = parameters.clone();
        let scope = parameters.scope().clone();
        scope.start_deferred(async move { fetch_object(&parameters, mode)?.wait().await })
    };
    let completion = async { complete_object(parameters)?.wait().await };
    let completed = while_fetching(fetching.clone().into_future(), completion).await?;
    let (data, work) = match completed {
        Ok(CompletedValue { json: JsonValue::Object(data), work }) => (Some(data), work),
        _ => (None, Work::new()),
    };
    let errors = parameters.error_accumulator.to_vec();
    if work.is_empty() {
        return Ok(RootResult { result: ExecutionResult::new(data, errors), work, fetching });
    }
    let first = ExecutionGroupResult::new(data, errors, work).instrumented(parameters)?;
    Ok(RootResult { result: ExecutionResult::new(first.data, first.errors), work: first.work, fetching })
}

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

    request.add_root_result(&root_result);
    request.add_root_result(&query_result);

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
    Ok(Arc::new(ExecutionParameters {
        constants: Constants {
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
            waits_for_fields_without_defer: !query_plan.contains_defer_directive(),
            key_tree_builders: Arc::default(),
            exception_handler: operation.exception_handler,
            instrumentation: operation.instrumentation,
        },
        request,
        step_info: ExecutionStepInfo::root(&root_result.object_type().name),
        current_object_engine_result: root_result,
        query_engine_result: query_result,
        coerced_variables,
        query_plan_index: query_plan.index(),
        selection_set: query_plan.selection_set.clone(),
        attribution: query_plan.attribution.clone(),
        query_plan,
        local_context: operation.local_context,
        source: operation.root,
        error_accumulator: Arc::default(),
        origin: ExecutionOrigin::Root,
        field: None,
        bypass_checks_during_completion: false,
        resolution_policy: ResolutionPolicy::Standard,
        mat_batch_depth: 0,
        defer_usages: Arc::default(),
        defer_map: DeferMap::default(),
        is_shadow_field_execution: false,
        is_child_plan: false,
        caller_override: None,
    }))
}

/// graphql-java: `NodeUtil.getOperation`.
fn find_operation<'a>(
    document: &'a Document,
    name: Option<&str>,
) -> Result<&'a Node<OperationDefinition>, GraphQLError> {
    let error = |message: String| GraphQLError {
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

/// The error for the client if a variable is wrong, which is the client's mistake.
fn variable_error(
    failure: &Throwable,
    document: &Document,
    definition: &OperationDefinition,
) -> Option<GraphQLError> {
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
