//! Makes the response from the results that `field_resolver` stored (section 6.4.3 of the GraphQL
//! specification).
//!
//! `complete_object` starts at an object and goes down: for each collected field it reads the raw value
//! and the access check from the `ObjectEngineResult`, turns failures into errors, serializes leaves, and
//! completes lists and nested objects in the same way. Errors go to the error accumulator of the
//! parameters. A failure, or a null where the schema allows none, makes the nearest nullable value around
//! it null.
//!
//! Completion does not start any fetching, except for a plain value that is wrong (see `plain_fields`). It can run
//! next to `field_resolver`, and waits for the cells that it needs. With `@defer`, the fields of other delivery groups are not completed here; they are left as
//! tasks (see `group`) in the `work` of the `CompletedValue`.
use std::sync::Arc;

use apollo_compiler::ast::{OperationType, Type};
use apollo_compiler::schema::{EnumType, ExtendedType};
use cortenql_errors::throwable::{IllegalArgumentException, Throwable};
use cortenql_graphql::scalars::{java_string, scalar_type, CoercingException, CoercionStage};
use serde_json::Value as JsonValue;

use crate::api::checker_result::CheckerResult;
use crate::api::engine_value::EngineValue;
use crate::api::graphql_error::GraphQLError;
use crate::api::JsonMap;
use crate::runtime::exceptions::{
    unwrap_exception_for_error, FieldCompletionException, NonNullableFieldWasNullException,
};
use crate::runtime::execution::collect_fields::{Collected, CollectedField, CollectedFields};
use crate::runtime::execution::field_helpers::{
    collect_fields, illegal_state, is_engine_managed_field, needs_new_stack, result_key,
};
use crate::runtime::execution::field_resolution_result::{EngineResult, FieldResolutionResult};
use crate::runtime::execution::field_resolver::{fetch_plain_field, fetch_plain_list, raw_result, PlainList};
use crate::runtime::execution::group::{execution_groups, Work};
use crate::runtime::execution::object_engine_result::{
    FieldCell, LazyResolutionResult, ObjectEngineResult, SlotValue, ACCESS_CHECK_SLOT, RAW_VALUE_SLOT,
};
use crate::runtime::execution::parameters::{ExecutionOrigin, ExecutionParameters, ParentFieldValue};
use crate::runtime::execution::plain_fields::{PlainObject, PlainValue};
#[cfg(test)]
use crate::runtime::execution::probe::Step;
use crate::runtime::incremental::defer::{new_defer_map, ExecutionPlan};
use crate::runtime::incremental::directive_validation::SUBSCRIPTION_DEFER_MESSAGE;
use crate::runtime::instrumentation::{completed, dispatched};
use crate::runtime::resolvers::data_fetcher::{field_location, DataFetchingEnvironment};
use crate::runtime::resolvers::exception_handler::{DataFetcherExceptionHandler, SimpleDataFetcherExceptionHandler};
use crate::runtime::value::Outcome;
use crate::runtime::value::Value;

/// A part of the response. A failure means that the object or list around it becomes null.
pub type Completed = Value<CompletedValue>;

/// A completed value with the work that `@defer` leaves below it. Upstream: `FieldCompletionResult` and
/// `ExecutionPlanResult`.
#[derive(Debug, Clone, Default)]
pub struct CompletedValue {
    /// The value as it appears in the response.
    pub json: JsonValue,
    /// The tasks for deferred fields at or below this value. Empty without `@defer`.
    pub work: Work,
}
impl From<JsonValue> for CompletedValue {
    fn from(json: JsonValue) -> Self {
        Self { json, work: Work::new() }
    }
}
/// A null with no work.
fn completed_null() -> Completed {
    Value::Ready(CompletedValue::default())
}

/// Completes the current object, as soon as the fields that it needs now are there.
///
/// It waits until the object is resolved, and normally also until all its fields are fetched (see
/// `waits_for_all_fields`). The value is a JSON object, or null if the object resolved to null. It is
/// `Failed` with a `FieldCompletionException` if the object failed to resolve, if a non-null field
/// of it is null, or if a subscription uses an enabled `@defer`; the errors are then in the accumulator.
/// An `Err` is a mistake in the engine or a failure of the instrumentation.
pub fn complete_object(parameters: &Arc<ExecutionParameters>) -> Outcome<Completed> {
    #[cfg(test)]
    parameters.request.probe.step(Step::CompleteObject, parameters)?;
    let observation = parameters.constants.instrumentation.begin_complete_object(parameters)?;
    let object = parameters.current_object_engine_result.clone();
    let collected = collect_fields(object.object_type(), parameters)?;

    let fields_resolved = waits_for_all_fields(parameters, &collected)?.then(|| object.fields_resolved());
    let ready = object.resolution().and_then(move |state| {
        Ok(match (state, fields_resolved) {
            (LazyResolutionResult::Value, Some(resolved)) => resolved.map(move |()| Ok(LazyResolutionResult::Value))?,
            (state, _) => Value::Ready(state),
        })
    })?;
    let parameters = parameters.clone();
    ready.then(move |state| {
        dispatched(&observation)?;
        match state {
            Err(failure) => {
                completed(&observation, Err(&failure))?;
                let errors = handle_failure(&failure, &parameters)?;
                parameters.plan.error_accumulator.add_all(errors.clone());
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
            let location = parameters.plan.query_plan.fragments.source.source_location(defer.location());
            let error = GraphQLError {
                locations: Some(location.into_iter().collect()),
                path: Some(parameters.path().clone()),
                ..GraphQLError::new(SUBSCRIPTION_DEFER_MESSAGE)
            };
            parameters.plan.error_accumulator.add(error.clone());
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

/// Whether completion waits until all fields of the object are fetched. Otherwise, each field is completed
/// when it is there.
///
/// Always true if there is only one result. Otherwise, the fields of another group must not hold up this
/// one, and a failed non-null field should make the object null without a wait for the others.
fn waits_for_all_fields(parameters: &ExecutionParameters, collected: &Collected) -> Outcome<bool> {
    if !parameters.constants.can_deliver_in_parts {
        return Ok(true);
    }
    // Other plans can select other fields of the same object.
    let is_shared = !matches!(parameters.origin, ExecutionOrigin::ObjectTraversal(_));
    if is_shared || !parameters.defer_usages.is_empty() || !collected.new_defer_usages.is_empty() {
        return Ok(false);
    }
    for field in collected.fields.values() {
        let is_deferred = field.occurrences().iter().any(|occurrence| occurrence.defer_usage.is_some());
        if is_deferred || is_non_null(parameters, field)? {
            return Ok(false);
        }
    }
    Ok(true)
}
/// Whether the schema declares the field as non-null. If such a field of the current object fails, the
/// object is null whatever the other fields are. Fails if the type has no such field.
fn is_non_null(parameters: &ExecutionParameters, field: &CollectedField) -> Outcome<bool> {
    let object_type = &parameters.current_object_engine_result.object_type().name;
    let definition = parameters.schema().schema().type_field(object_type, field.field_name());
    let definition = definition
        .map_err(|_| illegal_state(format!("Unknown field '{}' for type {object_type}", field.field_name())))?;
    Ok(definition.ty.is_non_null())
}

/// Completes the fields of the current group, and prepares tasks for the others (section 6.5 of the
/// incremental delivery proposal). Without `@defer` in reach, it completes all fields.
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

/// Completes each field on its own and makes an object of them. Fields that are in memory are read from there.
fn complete_fields(parameters: &Arc<ExecutionParameters>, fields: &CollectedFields) -> Outcome<Completed> {
    let mut values = Vec::with_capacity(fields.len());
    let object = PlainObject::new(parameters);
    for (name, field) in fields {
        if let Some(object) = object.as_ref().filter(|object| object.has(field)) {
            if let Some(json) = object.read(field) {
                values.push((name.to_string(), Value::Ready(json.into())));
                continue;
            }
            fetch_plain_field(parameters, field)?;
        }
        values.push((name.to_string(), FetchedField::new(parameters, field)?.complete()?));
    }
    to_object(parameters, values)
}

/// The object of these fields, in this order, with the work of all of them. Fails with the first failure
/// among the fields.
fn to_object(parameters: &ExecutionParameters, values: Vec<(String, Completed)>) -> Outcome<Completed> {
    let all = parameters.scope().wait_all(values.iter().map(|(_, value)| value));
    all.map(move |()| {
        let mut object = JsonMap::with_capacity(values.len());
        let mut work = Work::new();
        for (name, value) in values {
            let value = value.into_completed()?;
            object.insert(name, value.json);
            work.extend(value.work);
        }
        Ok(CompletedValue { json: JsonValue::Object(object), work })
    })
}

/// Completes the fields that the current object has in one group.
///
/// With two or more fields that are all nullable or known to the engine, it first completes those that the
/// engine knows (`__typename`, the `id` of a node), then waits for the others together before it
/// completes them, which makes no difference to the result. Otherwise each field is completed on its own,
/// so that a failed non-null field ends the object early.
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
            true => Some(fetched.clone().complete()?),
            false => None,
        };
        prepared.push((name.to_string(), fetched, early));
    }
    let early = Value::wait_all(prepared.iter().filter_map(|(_, _, early)| early.as_ref()));
    let fetched = Value::wait_all(prepared.iter().map(|(_, field, _)| &field.raw));
    let parameters = parameters.clone();
    let complete = move || {
        let mut values = Vec::with_capacity(prepared.len());
        for (name, field, early) in prepared {
            values.push((name, early.map_or_else(|| field.complete(), Ok)?));
        }
        to_object(&parameters, values)
    };
    early.then(move |early| match early {
        // The object may be null already.
        Err(_) => complete(),
        Ok(()) => fetched.then(move |_| complete()),
    })
}

/// A field of the current object, with the result that it has or will have.
#[derive(Clone)]
struct FetchedField {
    /// The field in the query.
    field: Arc<CollectedField>,
    /// The parameters of the field, not of the object.
    parameters: Arc<ExecutionParameters>,
    /// The slot for the fetched value.
    raw: Value<SlotValue>,
    /// The slot for the result of the access check.
    check: Value<SlotValue>,
}
impl FetchedField {
    /// Looks up the slots of the field in the current object. Does not wait for them. A field with invalid
    /// arguments has no slots and is failed.
    fn new(object_parameters: &Arc<ExecutionParameters>, field: &Arc<CollectedField>) -> Outcome<Self> {
        let object = &object_parameters.current_object_engine_result;
        let parameters = object_parameters.for_field(object.object_type(), field)?;
        let (raw, check) = match result_key(&parameters, field) {
            Ok(key) => (object.get_value(&key, RAW_VALUE_SLOT), object.get_value(&key, ACCESS_CHECK_SLOT)),
            Err(failure) => (Value::Failed(failure), Value::Ready(SlotValue::Null)),
        };
        Ok(Self { field: field.clone(), raw, check, parameters })
    }
    /// Completes the field, with its access check.
    fn complete(self) -> Outcome<Completed> {
        let result = checked_result(self.raw, self.check)?;
        complete_field(self.field, self.parameters, result)
    }
}

/// Completes a field from its result, and lets the instrumentation observe that.
///
/// A failed result becomes errors of the response and the field becomes null, or fails if it is non-null.
fn complete_field(
    field: Arc<CollectedField>,
    parameters: Arc<ExecutionParameters>,
    result: Value<Arc<FieldResolutionResult>>,
) -> Outcome<Completed> {
    let observation = match parameters.constants.instrumentation.begin_field_completion(&parameters) {
        Ok(observation) => observation,
        Err(failure) => return Ok(Value::Failed(failure)),
    };
    handle_failures(result, &parameters)?.and_then(move |(result, fetch_failure)| {
        #[cfg(test)]
        parameters.request.probe.step(Step::CompleteField, &parameters)?;
        dispatched(&observation)?;
        let value = complete_value(&field, &parameters, &result)?;
        if observation.is_none() {
            return Ok(value);
        }
        value.then(move |outcome| {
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

/// The result, or the failure of the access check.
///
/// The check is ignored if there is none, and if there is no value to guard: the field failed, or it is an object
/// that resolved to null.
fn checked_result(raw: Value<SlotValue>, check: Value<SlotValue>) -> Outcome<Value<Arc<FieldResolutionResult>>> {
    let result = raw.map(raw_result)?;
    if matches!(check, Value::Ready(SlotValue::Null)) {
        return Ok(result);
    }
    result.and_then(move |result| {
        if !result.errors.is_empty() && matches!(result.engine_result, EngineResult::Null) {
            return Ok(Value::Ready(result));
        }
        check.and_then(move |check| {
            let SlotValue::Checker(CheckerResult::Error(error)) = check else { return Ok(Value::Ready(result)) };
            let failure = error.error();
            let EngineResult::Object(object) = result.engine_result.clone() else {
                return Ok(Value::Failed(failure));
            };
            // A check can fail because the object turned out to be null. That does not matter then.
            object.resolution().then(move |_| {
                Ok(match object.is_resolved_to_null() {
                    Ok(true) => Value::Ready(result),
                    Ok(false) => Value::Failed(failure),
                    // The object could not be loaded. Only this field fails, also if all of this was ready before.
                    Err(failure) => Value::Failed(failure),
                })
            })
        })
    })
}

/// A result that never fails, and the failure that it was made from, if any.
type Handled = (Arc<FieldResolutionResult>, Option<Throwable>);

/// Turns a failure into a result with errors, and also gives the failure itself, without the wrappers
/// that do not belong in an error.
fn handle_failures(
    result: Value<Arc<FieldResolutionResult>>,
    parameters: &Arc<ExecutionParameters>,
) -> Outcome<Value<Handled>> {
    let parameters = parameters.clone();
    result.then(move |outcome| match outcome {
        Ok(result) => Ok(Value::Ready((result, None))),
        Err(failure) => {
            let errors = handle_failure(&failure, &parameters)?;
            let failure = unwrap_exception_for_error(&failure).clone();
            Ok(Value::Ready((Arc::new(FieldResolutionResult::from_errors(errors)), Some(failure))))
        }
    })
}

/// The errors that the exception handler of the operation makes of a failure. If that handler fails, the
/// simple one handles its failure instead.
fn handle_failure(failure: &Throwable, parameters: &Arc<ExecutionParameters>) -> Outcome<Vec<GraphQLError>> {
    let environment = DataFetchingEnvironment::of_failure(parameters)?;
    let handled = parameters.constants.exception_handler.handle(failure, &environment);
    handled.or_else(|failure| SimpleDataFetcherExceptionHandler.handle(&failure, &environment))
}

/// Adds the failure to the errors of the response, with the path and location of the field. Gives it
/// back as a `FieldCompletionException`.
fn record_failure(failure: Throwable, parameters: &ExecutionParameters, field: &CollectedField) -> Throwable {
    let failure = FieldCompletionException::at(failure, parameters.path(), field_location(parameters, field));
    parameters.plan.error_accumulator.add_all(failure.errors.clone());
    failure.into()
}

/// Completes the value of a field, or an item of it: a leaf, a list or an object. Adds the errors of the
/// result to the response, and applies the non-null rule of the type at this place.
fn complete_value(
    field: &Arc<CollectedField>,
    parameters: &Arc<ExecutionParameters>,
    result: &FieldResolutionResult,
) -> Outcome<Completed> {
    parameters.plan.error_accumulator.add_all(result.errors.iter().cloned());
    let completed = match &result.engine_result {
        EngineResult::Null => completed_null(),
        EngineResult::Leaf(value) => match complete_leaf(parameters, value) {
            Ok(value) => Value::Ready(value.into()),
            Err(failure) => Value::Failed(record_failure(failure, parameters, field)),
        },
        EngineResult::List(cells) => complete_list(field, parameters, cells)?,
        EngineResult::PlainList(list) => complete_plain_list(field, parameters, list, &result.original_source)?,
        EngineResult::Object(object) => complete_nested_object(field, parameters, object, result)?,
    };
    validate_non_null(parameters, completed)
}

/// Applies the non-null rule. At a nullable type, a failure becomes null. At a non-null type, a null adds
/// an error and fails, so that it goes on to the next value that can be null. If the operation turned off
/// null propagation, the null stays where it is.
fn validate_non_null(parameters: &Arc<ExecutionParameters>, completed: Completed) -> Outcome<Completed> {
    if !parameters.step_info.ty.is_non_null() {
        return completed.or_else(|_| Ok(completed_null()));
    }
    let parameters = parameters.clone();
    completed.and_then(move |value| {
        if !value.json.is_null() {
            return Ok(Value::Ready(value));
        }
        let failure = NonNullableFieldWasNullException { step_info: parameters.step_info.clone() };
        parameters.plan.error_accumulator.add(failure.to_graph_ql_error());
        Ok(match parameters.constants.operation.propagates_nulls {
            true => Value::Failed(failure.into()),
            false => Value::Ready(value),
        })
    })
}

/// Writes a list straight into the response if that is possible. Otherwise, completes its items one by one.
fn complete_plain_list(
    field: &Arc<CollectedField>,
    parameters: &Arc<ExecutionParameters>,
    list: &PlainList,
    value: &EngineValue,
) -> Outcome<Completed> {
    if let Some(plain) = PlainValue::new(parameters, field) {
        if let Some(json) = plain.write(value) {
            return Ok(Value::Ready(json.into()));
        }
        // Nothing was started for the items if they looked right.
        fetch_plain_list(parameters, field, list)?;
    }
    complete_list(field, parameters, &list.cells()?)
}

/// Completes the items of a list, each with its own access check, and waits for all of them. Fails if a
/// non-null item is null or failed.
fn complete_list(
    field: &Arc<CollectedField>,
    parameters: &Arc<ExecutionParameters>,
    cells: &[FieldCell],
) -> Outcome<Completed> {
    let observation = parameters.constants.instrumentation.begin_field_list_completion(parameters)?;
    dispatched(&observation)?;
    let mut items = Vec::with_capacity(cells.len());
    for (index, cell) in cells.iter().enumerate() {
        let item_parameters = parameters.for_list_item(index)?;
        let (raw, check) = (cell.get_value(RAW_VALUE_SLOT), cell.get_value(ACCESS_CHECK_SLOT));
        let item = handle_failures(checked_result(raw, check)?, &item_parameters)?;
        let field = field.clone();
        items.push(item.and_then(move |(item, _)| complete_value(&field, &item_parameters, &item))?);
    }
    parameters.scope().wait_all(&items).then(move |outcome| {
        let list = outcome.and_then(|()| {
            let mut list = Vec::with_capacity(items.len());
            let mut work = Work::new();
            for item in items {
                let item = item.into_completed()?;
                list.push(item.json);
                work.extend(item.work);
            }
            Ok(CompletedValue { json: JsonValue::Array(list), work })
        });
        completed(&observation, list.as_ref().map(|list| &list.json))?;
        Ok(Value::from_outcome(list))
    })
}

/// Completes the object that a field or item resolved to. For a `@parent` field, that is the object around
/// the current one, with the parameters that it was fetched with.
fn complete_nested_object(
    field: &CollectedField,
    parameters: &Arc<ExecutionParameters>,
    object: &ObjectEngineResult,
    result: &FieldResolutionResult,
) -> Outcome<Completed> {
    let object_parameters = match ParentFieldValue::of(&result.original_source) {
        Some(parent) => parameters.for_parent_field_traversal(field, &parent.parameters)?,
        None => parameters.for_object_traversal(field, object, &result.original_source)?,
    };
    if !needs_new_stack(parameters) {
        return complete_object(&object_parameters);
    }
    let completed = async move { complete_object(&object_parameters)?.wait().await };
    Ok(parameters.scope().start_on_new_stack(completed))
}

/// Serializes a scalar or enum value for the response. Fails if the value has no JSON form, or if the
/// type does not accept it.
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

/// Checks that the value is the name of a value of the enum. Only names in the schema that the request is
/// executed against are valid; module code can know others.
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
