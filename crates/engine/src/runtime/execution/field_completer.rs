//! Makes the response from the results that `field_resolver` stored (section 6.4.3 of the GraphQL
//! specification). Errors go to the error accumulator of the parameters.
use std::sync::Arc;

use apollo_compiler::ast::{OperationType, Type};
use apollo_compiler::schema::{EnumType, ExtendedType};
use serde_json::Value as JsonValue;
use viaduct_errors::throwable::{IllegalArgumentException, Throwable};
use viaduct_graphql::scalars::{java_string, scalar_type, CoercingException, CoercionStage};

use crate::api::checker_result::CheckerResult;
use crate::api::engine_value::EngineValue;
use crate::api::graph_ql_error::GraphQLError;
use crate::api::JsonMap;
use crate::deferred::deferred::Outcome;
use crate::runtime::exceptions::{
    unwrap_exception_for_error, FieldCompletionException, NonNullableFieldWasNullException,
};
use crate::runtime::execution::collect_fields::{Collected, CollectedField, CollectedFields};
use crate::runtime::execution::field_helpers::{collect_fields, illegal_state, is_engine_managed_field, result_key};
use crate::runtime::execution::field_resolution_result::{EngineResult, FieldResolutionResult};
use crate::runtime::execution::field_resolver::raw_result;
use crate::runtime::execution::group::{execution_groups, Work};
use crate::runtime::execution::object_engine_result::{
    FieldCell, LazyResolutionResult, ObjectEngineResult, SlotValue, ACCESS_CHECK_SLOT, RAW_VALUE_SLOT,
};
use crate::runtime::execution::parameters::{ExecutionOrigin, ExecutionParameters, ParentFieldValue};
use crate::runtime::incremental::defer::{new_defer_map, ExecutionPlan};
use crate::runtime::incremental::directive_validation::SUBSCRIPTION_DEFER_MESSAGE;
use crate::runtime::instrumentation::{completed, dispatched};
use crate::runtime::resolvers::data_fetcher::{field_location, DataFetchingEnvironment};
use crate::runtime::resolvers::exception_handler::{DataFetcherExceptionHandler, SimpleDataFetcherExceptionHandler};
use crate::runtime::value::Value;

/// A part of the response. A failure means that the object or list around it becomes null.
pub type Completed = Value<CompletedValue>;

/// Upstream: `FieldCompletionResult` and `ExecutionPlanResult`.
#[derive(Debug, Clone, Default)]
pub struct CompletedValue {
    pub json: JsonValue,
    /// What `@defer` leaves for later.
    pub work: Work,
}
impl From<JsonValue> for CompletedValue {
    fn from(json: JsonValue) -> Self {
        Self { json, work: Work::new() }
    }
}
fn completed_null() -> Completed {
    Value::Sync(CompletedValue::default())
}

/// A directive for queries that is only there during a migration at Airbnb.
const BYPASS_POLICY_CHECK_DIRECTIVE: &str = "bypassPolicyCheck";

fn bypasses_checks(field: &CollectedField, parameters: &ExecutionParameters) -> bool {
    parameters.bypass_checks_during_completion
        || (parameters.request.bypass_policy_check_directive_enabled
            && field.field().field.directives.has(BYPASS_POLICY_CHECK_DIRECTIVE))
}

/// Completes the current object, as soon as the fields that it needs now are there.
pub fn complete_object(parameters: &Arc<ExecutionParameters>) -> Outcome<Completed> {
    let observation = parameters.constants.instrumentation.begin_complete_object(parameters)?;
    let object = parameters.current_object_engine_result.clone();
    let collected = collect_fields(object.object_type(), parameters)?;

    let fields_resolved =
        waits_for_all_fields(parameters, &collected)?.then(|| object.field_resolution_state().deferred());
    let ready = Value::from_deferred(object.lazy_resolution_state().deferred()).flat_map(move |state| {
        Ok(match (state, fields_resolved) {
            (LazyResolutionResult::Value, Some(resolved)) => {
                Value::from_deferred(resolved).map(move |()| Ok(LazyResolutionResult::Value))?
            }
            (state, _) => Value::Sync(state),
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
                return Ok(completed_null());
            }
            Ok(LazyResolutionResult::Value) => {}
        }
        let is_subscription = parameters.constants.operation.operation_type == OperationType::Subscription;
        if let Some(defer) = collected.enabled_defer.as_ref().filter(|_| is_subscription) {
            let location = parameters.query_plan.fragments.source.source_location(defer.location());
            let error = GraphQLError {
                locations: Some(location.into_iter().collect()),
                path: Some(parameters.path().clone()),
                ..GraphQLError::new(SUBSCRIPTION_DEFER_MESSAGE)
            };
            parameters.error_accumulator.add(error.clone());
            let failure: Throwable = FieldCompletionException { errors: vec![error], cause: None }.into();
            completed(&observation, Err(&failure))?;
            return Ok(Value::Failed(failure));
        }

        complete_collected(&parameters, &collected)?.map(move |object| {
            completed(&observation, Ok(&object.json))?;
            Ok(object)
        })
    })
}

/// Otherwise, each field is completed when it is there. With incremental delivery, the fields of
/// another group must not hold up this one.
fn waits_for_all_fields(parameters: &ExecutionParameters, collected: &Collected) -> Outcome<bool> {
    if !parameters.request.incremental_execution_enabled {
        return Ok(true);
    }
    // Other plans can select other fields of the same object.
    let is_shared = !matches!(parameters.origin, ExecutionOrigin::ObjectTraversal(_));
    if is_shared || !parameters.defer_usages.is_empty() || !collected.new_defer_usages.is_empty() {
        return Ok(false);
    }
    if parameters.constants.waits_for_fields_without_defer && !parameters.is_child_plan {
        return Ok(true);
    }
    for field in collected.fields.values() {
        let is_deferred = field.occurrences().iter().any(|occurrence| occurrence.defer_usage.is_some());
        if is_deferred || is_non_null(parameters, field)? {
            return Ok(false);
        }
    }
    Ok(true)
}
/// If such a field of the current object fails, the object is null whatever the other fields are.
fn is_non_null(parameters: &ExecutionParameters, field: &CollectedField) -> Outcome<bool> {
    let object_type = &parameters.current_object_engine_result.object_type().name;
    let definition = parameters.schema().schema().type_field(object_type, field.field_name());
    let definition = definition.map_err(|_| {
        illegal_state(format!("Unknown field '{}' for type {object_type}", field.field_name()))
    })?;
    Ok(definition.ty.is_non_null())
}

/// Completes the fields of the current group, and prepares tasks for the others (section 6.5 of the
/// incremental delivery proposal).
fn complete_collected(parameters: &Arc<ExecutionParameters>, collected: &Collected) -> Outcome<Completed> {
    if !collected.requires_execution_plan(&parameters.defer_usages) {
        return complete_fields(parameters, &collected.fields);
    }
    let defer_map = new_defer_map(&collected.new_defer_usages, parameters.path(), &parameters.defer_map);
    let parameters = Arc::new(ExecutionParameters { defer_map, ..ExecutionParameters::clone(parameters) });
    let plan = ExecutionPlan::new(&collected.fields, &parameters.defer_usages);
    let completed = complete_group(&parameters, &plan.fields)?;
    if plan.new_groups.is_empty() {
        return Ok(completed);
    }
    completed.map(move |CompletedValue { json, work: below }| {
        let mut work = execution_groups(&parameters, plan.new_groups)?;
        work.extend(below);
        Ok(CompletedValue { json, work })
    })
}

fn complete_fields(parameters: &Arc<ExecutionParameters>, fields: &CollectedFields) -> Outcome<Completed> {
    let mut values = Vec::with_capacity(fields.len());
    for (name, field) in fields {
        values.push((name.to_string(), FetchedField::new(parameters, field)?.complete(parameters)?));
    }
    to_object(values)
}

fn to_object(values: Vec<(String, Completed)>) -> Outcome<Completed> {
    let all: Vec<_> = values.iter().map(|(_, value)| value.clone()).collect();
    Value::wait_all(&all).map(move |()| {
        let mut object = JsonMap::new();
        let mut work = Work::new();
        for (name, value) in values {
            let value = value.get_completed()?;
            object.insert(name, value.json);
            work.extend(value.work);
        }
        Ok(CompletedValue { json: JsonValue::Object(object), work })
    })
}

/// Completes the fields that the current object has in one group. It waits for them together if that
/// makes no difference, after the fields that the engine already knows.
pub(crate) fn complete_group(parameters: &Arc<ExecutionParameters>, fields: &CollectedFields) -> Outcome<Completed> {
    let mut can_wait = fields.len() >= 2;
    for field in fields.values() {
        can_wait = can_wait && (is_engine_managed_field(parameters, field) || !is_non_null(parameters, field)?);
    }
    if !can_wait {
        return complete_fields(parameters, fields);
    }
    let mut prepared = Vec::with_capacity(fields.len());
    for (name, field) in fields {
        let fetched = FetchedField::new(parameters, field)?;
        let early = match is_engine_managed_field(parameters, field) {
            true => Some(fetched.clone().complete(parameters)?),
            false => None,
        };
        prepared.push((name.to_string(), fetched, early));
    }
    let early: Vec<_> = prepared.iter().filter_map(|(_, _, early)| early.clone()).collect();
    let fetched: Vec<_> = prepared.iter().map(|(_, field, _)| field.raw.clone()).collect();
    let parameters = parameters.clone();
    let complete = move || {
        let mut values = Vec::with_capacity(prepared.len());
        for (name, field, early) in prepared {
            values.push((name, early.map_or_else(|| field.complete(&parameters), Ok)?));
        }
        to_object(values)
    };
    Value::wait_all(&early).then_compose(move |early| match early {
        // The object may be null already.
        Err(_) => complete(),
        Ok(()) => Value::wait_all(&fetched).then_compose(move |_| complete()),
    })
}

/// A field of the current object, with the result that it has or will have.
#[derive(Clone)]
struct FetchedField {
    field: Arc<CollectedField>,
    /// Of the field.
    parameters: Arc<ExecutionParameters>,
    raw: Value<SlotValue>,
    check: Value<SlotValue>,
}
impl FetchedField {
    fn new(object_parameters: &Arc<ExecutionParameters>, field: &Arc<CollectedField>) -> Outcome<Self> {
        let object = &object_parameters.current_object_engine_result;
        let parameters = object_parameters.for_field(object.object_type(), field)?;
        let key = result_key(&parameters, field)?;
        Ok(Self {
            field: field.clone(),
            raw: object.get_value(&key, RAW_VALUE_SLOT)?,
            check: object.get_value(&key, ACCESS_CHECK_SLOT)?,
            parameters,
        })
    }
    fn complete(self, object_parameters: &ExecutionParameters) -> Outcome<Completed> {
        let result = checked_result(self.raw, self.check, bypasses_checks(&self.field, object_parameters))?;
        complete_field(self.field, self.parameters, result)
    }
}

fn complete_field(
    field: Arc<CollectedField>,
    parameters: Arc<ExecutionParameters>,
    result: Value<Arc<FieldResolutionResult>>,
) -> Outcome<Completed> {

    let observation = match parameters.constants.instrumentation.begin_field_completion(&parameters) {
        Ok(observation) => observation,
        Err(failure) => return Ok(Value::Failed(failure)),
    };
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
                None => outcome.as_ref().map(|value| &value.json),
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
        EngineResult::Null => completed_null(),
        EngineResult::Leaf(value) => match complete_leaf(parameters, value) {
            Ok(value) => Value::Sync(value.into()),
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
        return completed.recover(|_| Ok(completed_null()));
    }
    let parameters = parameters.clone();
    completed.flat_map(move |value| {
        if !value.json.is_null() {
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
        let list = outcome.and_then(|()| {
            let mut list = Vec::with_capacity(items.len());
            let mut work = Work::new();
            for item in &items {
                let item = item.get_completed()?;
                list.push(item.json);
                work.extend(item.work);
            }
            Ok(CompletedValue { json: JsonValue::Array(list), work })
        });
        completed(&observation, list.as_ref().map(|list| &list.json))?;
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
