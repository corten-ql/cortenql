//! Executes an operation. Upstream: `ViaductExecutionStrategy` and `ExecuteRootSelectionSet`, with
//! what graphql-java does before them.
use std::future::IntoFuture;
use std::sync::Arc;

use apollo_compiler::ast::{Definition, Document, OperationDefinition, OperationType};
use apollo_compiler::Node;
use futures_util::future::{select, Either};
use serde_json::Value as JsonValue;
use vd_engine_api::engine_value::EngineValue;
use vd_engine_api::execution_attribution::ExecutionAttribution;
use vd_engine_api::execution_result::ExecutionResult;
use vd_engine_api::graph_ql_error::{ErrorClassification, GraphQLError};
use vd_engine_api::resolution_policy::ResolutionPolicy;
use vd_engine_api::JsonMap;
use vd_shared_deferred::deferred::Outcome;
use vd_shared_errors::throwable::Throwable;
use vd_shared_graphql::parsed_selections::FragmentDefinitions;
use vd_shared_graphql::values_resolver::{coerce_variable_values, InvalidVariableException};

use crate::composite_local_context::CompositeLocalContext;
use crate::data_fetcher_exception_handler::DataFetcherExceptionHandler;
use crate::engine_execution_context::{Release, RequestState};
use crate::execution_parameters::{Constants, ExecutionOrigin, ExecutionParameters, OperationContext};
use crate::execution_step_info::ExecutionStepInfo;
use crate::field_completer::complete_object;
use crate::field_execution_helpers::illegal_state;
use crate::field_resolver::{fetch_object, ExecutionMode};
use crate::instrumentation::{completed, dispatched, Instrumentation};
use crate::introspection::check_introspection;
use crate::legacy_input_interceptor::legacy_input_interceptor;
use crate::object_engine_result::ObjectEngineResult;
use crate::query_plan::factory::{DocumentKey, Parameters, QueryPlanFactory};
use crate::request_scope::RequestScope;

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
pub async fn execute(operation: OperationRequest) -> Outcome<ExecutionResult> {
    let _release = Release(operation.request.clone());
    let definition = match find_operation(&operation.document, operation.operation_name.as_deref()) {
        Ok(definition) => definition.clone(),
        Err(error) => return Ok(ExecutionResult::from_errors(vec![error])),
    };
    let schema = operation.request.active_schema.schema();
    let variable_definitions = definition.variables.iter().map(|variable| &**variable);
    let variables =
        coerce_variable_values(schema, variable_definitions, &operation.variables, Some(legacy_input_interceptor));
    let variables = match variables {
        Ok(variables) => variables,
        Err(failure) => {
            let error = variable_error(&failure, &operation.document, &definition).ok_or(failure)?;
            return Ok(ExecutionResult::from_errors(vec![error]));
        }
    };
    RequestScope::run(|scope| async move { execute_in(scope, operation, &definition, variables).await }).await
}

async fn execute_in(
    scope: RequestScope,
    operation: OperationRequest,
    definition: &OperationDefinition,
    variables: JsonMap,
) -> Outcome<ExecutionResult> {
    let is_introspection_disabled = operation.is_introspection_disabled;
    let parameters = root_parameters(scope, operation, definition, Arc::new(variables))?;
    if let Some(error) = check_introspection(&parameters, is_introspection_disabled)? {
        return Ok(ExecutionResult::from_errors(vec![error]));
    }
    let mode = match definition.operation_type {
        OperationType::Query => ExecutionMode::Normal,
        OperationType::Mutation | OperationType::Subscription => ExecutionMode::Serial,
    };
    let observation = parameters.constants.instrumentation.begin_execute_operation(&parameters)?;
    dispatched(&observation)?;
    let result = execute_root_selection_set(&parameters, mode).await;
    completed(&observation, result.as_ref())?;
    result
}

/// Fetches and completes the fields at the same time. The data is null if a failure reached the root.
pub async fn execute_root_selection_set(
    parameters: &Arc<ExecutionParameters>,
    mode: ExecutionMode,
) -> Outcome<ExecutionResult> {
    let resolution = {
        let parameters = parameters.clone();
        let scope = parameters.scope().clone();
        scope.start_deferred(async move { fetch_object(&parameters, mode)?.wait().await })
    };
    let completion = Box::pin(async { complete_object(parameters)?.wait().await });
    let data = match select(resolution.into_future(), completion).await {
        // Completion would wait for ever for fields that were not fetched.
        Either::Left((Err(failure), _)) => return Err(failure),
        Either::Left((Ok(()), completion)) => completion.await,
        Either::Right((completed, _)) => completed,
    };
    let data = match data {
        Ok(JsonValue::Object(data)) => Some(data),
        _ => None,
    };
    Ok(ExecutionResult::new(data, parameters.error_accumulator.to_vec()))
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
