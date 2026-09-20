//! Makes the response from the results that `field_resolver` stored (section 6.4.3 of the GraphQL
//! specification). Errors go to the error accumulator of the parameters.
use std::sync::Arc;

use apollo_compiler::ast::{OperationType, Type};
use apollo_compiler::schema::{EnumType, ExtendedType};
use serde_json::Value as JsonValue;
use vd_engine_api::checker_result::CheckerResult;
use vd_engine_api::engine_value::EngineValue;
use vd_engine_api::graph_ql_error::GraphQLError;
use vd_engine_api::JsonMap;
use vd_shared_deferred::deferred::Outcome;
use vd_shared_errors::throwable::{IllegalArgumentException, Throwable};
use vd_shared_graphql::scalars::{java_string, scalar_type, CoercingException, CoercionStage};

use crate::collect_fields::CollectedField;
use crate::data_fetcher::{field_location, DataFetchingEnvironment};
use crate::data_fetcher_exception_handler::{DataFetcherExceptionHandler, SimpleDataFetcherExceptionHandler};
use crate::exceptions::{unwrap_exception_for_error, FieldCompletionException, NonNullableFieldWasNullException};
use crate::execution_parameters::{ExecutionParameters, ParentFieldValue};
use crate::field_execution_helpers::{collect_fields, illegal_state, result_key};
use crate::field_resolution_result::{EngineResult, FieldResolutionResult};
use crate::field_resolver::raw_result;
use crate::instrumentation::{completed, dispatched};
use crate::object_engine_result::{
    FieldCell, LazyResolutionResult, ObjectEngineResult, SlotValue, ACCESS_CHECK_SLOT, RAW_VALUE_SLOT,
};
use crate::value::Value;

/// A part of the response. A failure means that the object or list around it becomes null.
/// Upstream: `FieldCompletionResult`.
pub type Completed = Value<JsonValue>;

/// A directive for queries that is only there during a migration at Airbnb.
const BYPASS_POLICY_CHECK_DIRECTIVE: &str = "bypassPolicyCheck";

fn bypasses_checks(field: &CollectedField, parameters: &ExecutionParameters) -> bool {
    parameters.bypass_checks_during_completion
        || (parameters.request.bypass_policy_check_directive_enabled
            && field.field().field.directives.has(BYPASS_POLICY_CHECK_DIRECTIVE))
}

/// Completes the current object, as soon as all of its fields are there.
pub fn complete_object(parameters: &Arc<ExecutionParameters>) -> Outcome<Completed> {
    let observation = parameters.constants.instrumentation.begin_complete_object(parameters)?;
    let object = parameters.current_object_engine_result.clone();
    let collected = collect_fields(object.object_type(), parameters)?;

    let fields_resolved = object.field_resolution_state().deferred();
    let ready = Value::from_deferred(object.lazy_resolution_state().deferred()).flat_map(move |state| {
        Ok(match state {
            LazyResolutionResult::Null => Value::Sync(state),
            LazyResolutionResult::Value => Value::from_deferred(fields_resolved).map(move |()| Ok(state))?,
        })
    })?;
    let parameters = parameters.clone();
    ready.then_compose(move |state| {
        dispatched(&observation)?;
        match state {
            Err(failure) => {
                completed(&observation, Err(&failure))?;
                let errors = handle_failure(&failure, &parameters)?;
                parameters.error_accumulator.add_all(errors.clone());
                return Ok(Value::Failed(FieldCompletionException { errors, cause: Some(failure) }.into()));
            }
            Ok(LazyResolutionResult::Null) => {
                completed(&observation, Ok(&JsonValue::Null))?;
                return Ok(Value::Sync(JsonValue::Null));
            }
            Ok(LazyResolutionResult::Value) => {}
        }
        let is_subscription = parameters.constants.operation.operation_type == OperationType::Subscription;
        if let Some(defer) = collected.enabled_defer.as_ref().filter(|_| is_subscription) {
            let location = parameters.query_plan.fragments.source.source_location(defer.location());
            let message =
                "The @defer directive is not supported on subscription operations. Disable it with if: false.";
            let error = GraphQLError {
                locations: Some(location.into_iter().collect()),
                path: Some(parameters.path().clone()),
                ..GraphQLError::new(message)
            };
            parameters.error_accumulator.add(error.clone());
            let failure: Throwable = FieldCompletionException { errors: vec![error], cause: None }.into();
            completed(&observation, Err(&failure))?;
            return Ok(Value::Failed(failure));
        }

        let mut names = Vec::with_capacity(collected.fields.len());
        let mut values = Vec::with_capacity(collected.fields.len());
        for (name, field) in &collected.fields {
            names.push(name.to_string());
            values.push(complete_field(&parameters, field)?);
        }
        Value::wait_all(&values).map(move |()| {
            let values = names.into_iter().zip(&values).map(|(name, value)| Ok((name, value.get_completed()?)));
            let object = JsonValue::Object(values.collect::<Outcome<JsonMap>>()?);
            completed(&observation, Ok(&object))?;
            Ok(object)
        })
    })
}

/// Completes a field of the current object.
fn complete_field(object_parameters: &Arc<ExecutionParameters>, field: &Arc<CollectedField>) -> Outcome<Completed> {
    let object = &object_parameters.current_object_engine_result;
    let parameters = object_parameters.for_field(object.object_type(), field)?;
    let key = result_key(&parameters, field)?;
    let raw = object.get_value(&key, RAW_VALUE_SLOT)?;
    let check = object.get_value(&key, ACCESS_CHECK_SLOT)?;
    let result = checked_result(raw, check, bypasses_checks(field, object_parameters))?;

    let observation = match parameters.constants.instrumentation.begin_field_completion(&parameters) {
        Ok(observation) => observation,
        Err(failure) => return Ok(Value::Failed(failure)),
    };
    let field = field.clone();
    handle_failures(result, &parameters)?.flat_map(move |(result, fetch_failure)| {
        dispatched(&observation)?;
        let value = complete_value(&field, &parameters, &result)?;
        if observation.is_none() {
            return Ok(value);
        }
        value.then_compose(move |outcome| {
            let observed = match &fetch_failure {
                // The observer sees the actual failure, even if the field just becomes null.
                Some(failure) => Err(failure),
                None => outcome.as_ref(),
            };
            Ok(match completed(&observation, observed) {
                Ok(()) => Value::from_outcome(outcome),
                Err(failure) => Value::Failed(record_failure(failure, &parameters, &field)),
            })
        })
    })
}

/// The result, or the failure of the access check. Errors of the result come first.
fn checked_result(
    raw: Value<SlotValue>,
    check: Value<SlotValue>,
    bypasses_check: bool,
) -> Outcome<Value<Arc<FieldResolutionResult>>> {
    let result = raw.map(raw_result)?;
    if bypasses_check || matches!(check, Value::Sync(SlotValue::Null)) {
        return Ok(result);
    }
    result.flat_map(move |result| {
        if !result.errors.is_empty() {
            return Ok(Value::Sync(result));
        }
        check.flat_map(move |check| {
            let SlotValue::Checker(CheckerResult::Error(error)) = check else { return Ok(Value::Sync(result)) };
            let failure = error.error();
            let EngineResult::Object(object) = result.engine_result.clone() else {
                return Ok(Value::Failed(failure));
            };
            // A check can fail because the object turned out to be null. That does not matter then.
            Value::from_deferred(object.lazy_resolution_state().deferred()).then_compose(move |_| {
                Ok(match object.is_resolved_to_null()? {
                    true => Value::Sync(result),
                    false => Value::Failed(failure),
                })
            })
        })
    })
}

type Handled = (Arc<FieldResolutionResult>, Option<Throwable>);

/// Turns a failure into a result with errors, and also gives the failure itself.
fn handle_failures(
    result: Value<Arc<FieldResolutionResult>>,
    parameters: &Arc<ExecutionParameters>,
) -> Outcome<Value<Handled>> {
    let parameters = parameters.clone();
    result.then_apply(move |outcome| match outcome {
        Ok(result) => Ok((result, None)),
        Err(failure) => {
            let errors = handle_failure(&failure, &parameters)?;
            let failure = unwrap_exception_for_error(&failure).clone();
            Ok((Arc::new(FieldResolutionResult::from_errors(errors)), Some(failure)))
        }
    })
}

fn handle_failure(failure: &Throwable, parameters: &Arc<ExecutionParameters>) -> Outcome<Vec<GraphQLError>> {
    let environment = DataFetchingEnvironment::new(parameters)?;
    let handled = parameters.constants.exception_handler.handle(failure, &environment);
    handled.or_else(|failure| SimpleDataFetcherExceptionHandler.handle(&failure, &environment))
}

/// Adds the failure to the errors of the response.
fn record_failure(failure: Throwable, parameters: &ExecutionParameters, field: &CollectedField) -> Throwable {
    let failure = FieldCompletionException::at(failure, parameters.path(), field_location(parameters, field));
    parameters.error_accumulator.add_all(failure.errors.clone());
    failure.into()
}

/// Completes the value of a field, or an item of it.
fn complete_value(
    field: &Arc<CollectedField>,
    parameters: &Arc<ExecutionParameters>,
    result: &FieldResolutionResult,
) -> Outcome<Completed> {
    parameters.error_accumulator.add_all(result.errors.iter().cloned());
    let completed = match &result.engine_result {
        EngineResult::Null => Value::Sync(JsonValue::Null),
        EngineResult::Leaf(value) => match complete_leaf(parameters, value) {
            Ok(value) => Value::Sync(value),
            Err(failure) => Value::Failed(record_failure(failure, parameters, field)),
        },
        EngineResult::List(cells) => complete_list(field, parameters, cells)?,
        EngineResult::Object(object) => complete_nested_object(field, parameters, object, result)?,
    };
    validate_non_null(parameters, completed)
}

/// A failure, or a null that is not allowed, goes on to the next value that can be null.
fn validate_non_null(parameters: &Arc<ExecutionParameters>, completed: Completed) -> Outcome<Completed> {
    if !parameters.step_info.ty.is_non_null() {
        return completed.recover(|_| Ok(Value::Sync(JsonValue::Null)));
    }
    let parameters = parameters.clone();
    completed.flat_map(move |value| {
        if !value.is_null() {
            return Ok(Value::Sync(value));
        }
        let failure = NonNullableFieldWasNullException { step_info: parameters.step_info.clone() };
        parameters.error_accumulator.add(failure.to_graph_ql_error());
        Ok(match parameters.constants.operation.propagates_nulls {
            true => Value::Failed(failure.into()),
            false => Value::Sync(value),
        })
    })
}

fn complete_list(
    field: &Arc<CollectedField>,
    parameters: &Arc<ExecutionParameters>,
    cells: &[FieldCell],
) -> Outcome<Completed> {
    let bypasses_checks = bypasses_checks(field, parameters);
    let observation = parameters.constants.instrumentation.begin_field_list_completion(parameters)?;
    dispatched(&observation)?;
    let mut items = Vec::with_capacity(cells.len());
    for (index, cell) in cells.iter().enumerate() {
        let item_parameters = parameters.for_list_item(index)?;
        let (raw, check) = (cell.get_value(RAW_VALUE_SLOT)?, cell.get_value(ACCESS_CHECK_SLOT)?);
        let item = handle_failures(checked_result(raw, check, bypasses_checks)?, &item_parameters)?;
        let field = field.clone();
        items.push(item.flat_map(move |(item, _)| complete_value(&field, &item_parameters, &item))?);
    }
    Value::wait_all(&items).then_compose(move |outcome| {
        let list = outcome.and_then(|()| items.iter().map(Value::get_completed).collect::<Outcome<JsonValue>>());
        completed(&observation, list.as_ref())?;
        Ok(Value::from_outcome(list))
    })
}

fn complete_nested_object(
    field: &CollectedField,
    parameters: &Arc<ExecutionParameters>,
    object: &ObjectEngineResult,
    result: &FieldResolutionResult,
) -> Outcome<Completed> {
    let (context, policy) = (&result.local_context, result.resolution_policy);
    let object_parameters = match ParentFieldValue::of(&result.original_source) {
        Some(parent) => parameters.for_parent_field_traversal(field, &parent.parameters, context, policy)?,
        None => parameters.for_object_traversal(field, object, context, &result.original_source, policy)?,
    };
    complete_object(&object_parameters)
}

fn complete_leaf(parameters: &ExecutionParameters, value: &EngineValue) -> Outcome<JsonValue> {
    let (Type::Named(name) | Type::NonNullNamed(name)) = &parameters.step_info.ty else {
        return Err(illegal_state("Expected a leaf type"));
    };
    let Some(json) = value.to_json() else {
        let message = format!("Can't serialize value of type '{name}'");
        return Err(CoercingException { stage: CoercionStage::Serialize, message }.into());
    };
    match parameters.schema().schema().types.get(name) {
        Some(ExtendedType::Enum(definition)) => complete_enum(definition, json),
        _ => scalar_type(name).serialize(&json),
    }
}

/// Only names in the schema that the request is executed against are valid. Tenant code can know others.
fn complete_enum(definition: &EnumType, value: JsonValue) -> Outcome<JsonValue> {
    match &value {
        JsonValue::String(name) if definition.values.contains_key(name.as_str()) => Ok(value),
        JsonValue::String(name) => {
            let message = format!("Invalid enum value '{name}' for type '{}'", definition.name);
            Err(IllegalArgumentException(message).into())
        }
        other => {
            let (name, value) = (&definition.name, java_string(other));
            let message = format!("Invalid input for enum '{name}'. Unknown value '{value}'");
            Err(CoercingException { stage: CoercionStage::Serialize, message }.into())
        }
    }
}
