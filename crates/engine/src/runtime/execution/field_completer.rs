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
use cortenql_errors::error::{Error, InvalidArgumentError};
use cortenql_graphql::scalars::{scalar_type, value_text, CoercionError, CoercionStage};
use serde_json::Value as JsonValue;

use crate::api::engine_value::EngineValue;
use crate::api::graphql_error::GraphQLError;
use crate::api::JsonMap;
use crate::runtime::exceptions::{FieldCompletionException, NonNullableFieldWasNullException};
use crate::runtime::execution::collect_fields::{Collected, CollectedField, CollectedFields};
use crate::runtime::execution::context::RequestState;
use crate::runtime::execution::field_helpers::{
    collect_fields, internal_error, is_engine_managed_field, needs_new_stack, result_or_failure_key,
};
use crate::runtime::execution::field_resolution_result::{EngineResult, FieldResolutionResult};
use crate::runtime::execution::field_resolver::{
    check_failure, fetch_plain_field, fetch_plain_list, raw_result, PlainList,
};
use crate::runtime::execution::group::{execution_groups, Work};
use crate::runtime::execution::object_engine_result::{
    FieldCell, LazyResolutionResult, ObjectEngineResult, SlotValue, ACCESS_CHECK_SLOT, RAW_VALUE_SLOT,
};
use crate::runtime::execution::parameters::{
    Constants, ExecutionOrigin, ExecutionParameters, ParentFieldValue, PlanParameters,
};
use crate::runtime::execution::plain_fields::{PlainObject, PlainValue};
#[cfg(test)]
use crate::runtime::execution::probe::Step;
use crate::runtime::incremental::defer::{new_defer_map, ExecutionPlan};
use crate::runtime::incremental::directive_validation::SUBSCRIPTION_DEFER_MESSAGE;
use crate::runtime::resolvers::data_fetcher::{field_location, DataFetchingEnvironment};
use crate::runtime::resolvers::exception_handler::{
    guard_error_handling, DataFetcherExceptionHandler, SimpleDataFetcherExceptionHandler,
};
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
/// An `Err` is a mistake in the engine.
pub fn complete_object(parameters: &Arc<ExecutionParameters>) -> Outcome<Completed> {
    #[cfg(test)]
    parameters.request.probe.step(Step::CompleteObject, parameters)?;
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
        match state {
            Err(failure) => {
                let errors = handle_failure(&failure, &parameters)?;
                parameters.plan.error_accumulator.add_all(errors.clone());
                return Ok(Value::Failed(FieldCompletionException { errors, cause: Some(failure) }.into()));
            }
            Ok(LazyResolutionResult::Null) => return Ok(completed_null()),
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
            let failure: Error = FieldCompletionException { errors: vec![error], cause: None }.into();
            return Ok(Value::Failed(failure));
        }

        complete_collected(&parameters, &collected)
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
        .map_err(|_| internal_error(format!("Unknown field '{}' for type {object_type}", field.field_name())))?;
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
    /// Looks up the slots of the field in the current object. Does not wait for them.
    fn new(object_parameters: &Arc<ExecutionParameters>, field: &Arc<CollectedField>) -> Outcome<Self> {
        let object = &object_parameters.current_object_engine_result;
        let parameters = object_parameters.for_field(object.object_type(), field)?;
        let key = result_or_failure_key(&parameters, field);
        let (raw, check) = (object.get_value(&key, RAW_VALUE_SLOT), object.get_value(&key, ACCESS_CHECK_SLOT));
        Ok(Self { field: field.clone(), raw, check, parameters })
    }
    /// Completes the field, with its access check. A field that was skipped is null without an error, since the one
    /// that failed before it has the error.
    fn complete(self) -> Outcome<Completed> {
        let Self { field, parameters, raw, check } = self;
        raw.then(move |raw| {
            if let Ok(SlotValue::Skipped) = raw {
                return Ok(completed_null());
            }
            let result = checked_result(Value::from_outcome(raw), check, &parameters)?;
            complete_field(field, parameters, result)
        })
    }
}

/// Whether the current object becomes null because of this field, which has to be fetched.
///
/// Completes the field for that, but drops the result: its errors are recorded and reported when the object is
/// completed.
pub(crate) fn makes_object_null(
    parameters: &Arc<ExecutionParameters>,
    field: &Arc<CollectedField>,
) -> Outcome<Value<bool>> {
    if !is_non_null(parameters, field)? {
        return Ok(Value::Ready(false));
    }
    let exception_handler = Arc::new(SimpleDataFetcherExceptionHandler);
    let constants = Constants { exception_handler, ..Constants::clone(&parameters.constants) };
    let plan = PlanParameters { error_accumulator: Arc::default(), ..PlanParameters::clone(&parameters.plan) };
    let trial = ExecutionParameters { constants: Arc::new(constants), ..(*parameters.with_plan(plan)).clone() };
    let completed = FetchedField::new(&Arc::new(trial), field)?.complete()?;
    completed.map(|_| Ok(false))?.or_else(|_| Ok(Value::Ready(true)))
}

/// Completes a field from its result.
///
/// A failed result becomes errors of the response and the field becomes null, or fails if it is non-null.
fn complete_field(
    field: Arc<CollectedField>,
    parameters: Arc<ExecutionParameters>,
    result: Value<Arc<FieldResolutionResult>>,
) -> Outcome<Completed> {
    handle_failures(result, &parameters)?.and_then(move |result| {
        #[cfg(test)]
        parameters.request.probe.step(Step::CompleteField, &parameters)?;
        complete_value(&field, &parameters, &result)
    })
}

/// The result, or the failure of the access check.
///
/// A client without access only learns that. If the field failed as well, its failure goes to the exception handler,
/// which can report it, but not into the response.
fn checked_result(
    raw: Value<SlotValue>,
    check: Value<SlotValue>,
    parameters: &Arc<ExecutionParameters>,
) -> Outcome<Value<Arc<FieldResolutionResult>>> {
    let result = raw.map(raw_result)?;
    if matches!(check, Value::Ready(SlotValue::Null)) {
        return Ok(result);
    }
    let parameters = parameters.clone();
    result.then(move |result| {
        check.then(move |check| {
            let Some(denial) = check_failure(check) else { return Ok(Value::from_outcome(result)) };
            let loaded = match result.as_deref() {
                Ok(FieldResolutionResult { engine_result: EngineResult::Object(object), .. }) => object.resolution(),
                Ok(_) => return Ok(Value::Failed(denial)),
                Err(failure) => Value::Failed(failure.clone()),
            };
            loaded.then(move |loaded| {
                if let Err(failure) = loaded {
                    handle_failure(&failure, &parameters)?;
                }
                Ok(Value::Failed(denial))
            })
        })
    })
}

/// Turns a failure into a result with errors.
fn handle_failures(
    result: Value<Arc<FieldResolutionResult>>,
    parameters: &Arc<ExecutionParameters>,
) -> Outcome<Value<Arc<FieldResolutionResult>>> {
    let parameters = parameters.clone();
    result.then(move |outcome| match outcome {
        Ok(result) => Ok(Value::Ready(result)),
        Err(failure) => {
            let errors = handle_failure(&failure, &parameters)?;
            Ok(Value::Ready(Arc::new(FieldResolutionResult::from_errors(errors))))
        }
    })
}

/// The errors that the exception handler of the operation makes of a failure. If that handler fails or panics,
/// the simple one handles its failure instead.
fn handle_failure(failure: &Error, parameters: &Arc<ExecutionParameters>) -> Outcome<Vec<GraphQLError>> {
    let environment = DataFetchingEnvironment::of_failure(parameters)?;
    let handler = &parameters.constants.exception_handler;
    let handled = guard_error_handling("The exception handler", || handler.handle(failure, &environment));
    handled
        .and_then(|handled| handled)
        .or_else(|failure| SimpleDataFetcherExceptionHandler.handle(&failure, &environment))
}

/// Adds the failure to the errors of the response, with the path and location of the field. Gives it
/// back as a `FieldCompletionException`.
fn record_failure(failure: Error, parameters: &ExecutionParameters, field: &CollectedField) -> Error {
    let failure = FieldCompletionException::at(failure, field_location(parameters, field), parameters);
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
        EngineResult::Object(object) if is_hidden(parameters, object) => {
            let message = "The client gets no value here, because its schema does not have the type of the object";
            Value::Failed(record_failure(Error::message(message), parameters, field))
        }
        EngineResult::Object(object) => complete_nested_object(field, parameters, object, result)?,
    };
    validate_non_null(parameters, completed)
}

/// Applies the non-null rule. At a nullable type, a failure becomes null. At a non-null type, a null adds
/// an error and fails, so that it goes on to the next value that can be null. If the operation turned off
/// null propagation, a failure becomes null here too, and the null stays where it is.
///
/// That is a choice of the client for its own answer. The operations of a resolver do not follow it: whether the next
/// mutation in `ctx.mutation` runs must not depend on who called.
///
/// The error of a failure was added where it failed.
fn validate_non_null(parameters: &Arc<ExecutionParameters>, completed: Completed) -> Outcome<Completed> {
    if !parameters.step_info.ty.is_non_null() {
        return completed.or_else(|_| Ok(completed_null()));
    }
    let propagates_nulls = parameters.constants.operation.propagates_nulls || parameters.is_child_plan;
    let completed = match propagates_nulls {
        true => completed,
        false => completed.or_else(|_| Ok(completed_null()))?,
    };
    let parameters = parameters.clone();
    completed.and_then(move |value| {
        if !value.json.is_null() {
            return Ok(Value::Ready(value));
        }
        let failure = NonNullableFieldWasNullException { step_info: parameters.step_info.clone() };
        parameters.plan.error_accumulator.add(failure.to_graph_ql_error());
        Ok(match propagates_nulls {
            true => Value::Failed(failure.into()),
            false => Value::Ready(value),
        })
    })
}

/// Writes a list straight into the response if that is possible. Otherwise, completes its items one by one.
fn complete_plain_list(
    field: &Arc<CollectedField>,
    parameters: &Arc<ExecutionParameters>,
    list: &Arc<PlainList>,
    value: &EngineValue,
) -> Outcome<Completed> {
    if let Some(plain) = PlainValue::new(parameters, field) {
        if let Some(json) = plain.write(value) {
            return Ok(Value::Ready(json.into()));
        }
        // Nothing was started for the items if they looked right.
        fetch_plain_list(parameters, field, list)?;
    }
    if list.is_answered_for_another(field) {
        // Then maybe nobody has fetched the items for this one.
        fetch_plain_list(parameters, field, list)?;
    }
    if let Some(answer) = list.answer_of(field) {
        let (field, parameters, list) = (field.clone(), parameters.clone(), list.clone());
        return answer.is_known().and_then(move |()| {
            if let Some(json) = answer.take() {
                return Ok(Value::Ready(json.into()));
            }
            // Something was wrong, or another place with the same list has the answer already.
            fetch_plain_list(&parameters, &field, &list)?;
            complete_list(&field, &parameters, &list.cells()?)
        });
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
    let mut items = Vec::with_capacity(cells.len());
    for (index, cell) in cells.iter().enumerate() {
        let item_parameters = parameters.for_list_item(index)?;
        let (raw, check) = (cell.get_value(RAW_VALUE_SLOT), cell.get_value(ACCESS_CHECK_SLOT));
        let item = handle_failures(checked_result(raw, check, &item_parameters)?, &item_parameters)?;
        let field = field.clone();
        items.push(item.and_then(move |item| complete_value(&field, &item_parameters, &item))?);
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
        Ok(Value::from_outcome(list))
    })
}

/// Whether the schema of the client does not have this object here: its type, or that this is one of the types of the
/// interface or union. Resolvers work with the full schema, so they can return it, and read it from `ctx.mutation`.
fn is_hidden(parameters: &ExecutionParameters, object: &ObjectEngineResult) -> bool {
    let RequestState { scoped_schema, active_schema, .. } = &*parameters.request;
    let (declared, actual) = (parameters.step_info.ty.inner_named_type(), &object.object_type().name);
    let schema = scoped_schema.schema();
    let is_scoped = scoped_schema != active_schema && !parameters.is_child_plan;
    is_scoped && declared != actual && !schema.is_subtype(declared, actual)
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
        return Err(internal_error("Expected a leaf type"));
    };
    let Some(json) = value.to_json() else {
        let message = format!("Can't serialize value of type '{name}'");
        return Err(CoercionError { stage: CoercionStage::Serialize, message }.into());
    };
    let RequestState { scoped_schema, active_schema, .. } = &*parameters.request;
    match active_schema.schema().types.get(name) {
        Some(ExtendedType::Enum(definition)) => {
            let json = complete_enum(definition, json)?;
            let is_visible = matches!(scoped_schema.schema().types.get(name),
                Some(ExtendedType::Enum(visible)) if json.as_str().is_some_and(|value| visible.values.contains_key(value)));
            if !is_visible && !parameters.is_child_plan {
                let message = "The client gets no value here, because its schema does not have this value of the enum";
                return Err(Error::message(message));
            }
            Ok(json)
        }
        _ => scalar_type(name).serialize(&json),
    }
}

/// Checks that the value is the name of a value of the enum in the schema that the request is executed against. Module
/// code can know others.
fn complete_enum(definition: &EnumType, value: JsonValue) -> Outcome<JsonValue> {
    match &value {
        JsonValue::String(name) if definition.values.contains_key(name.as_str()) => Ok(value),
        JsonValue::String(name) => {
            let message = format!("Invalid enum value '{name}' for type '{}'", definition.name);
            Err(InvalidArgumentError(message).into())
        }
        other => {
            let (name, value) = (&definition.name, value_text(other));
            let message = format!("Invalid input for enum '{name}'. Unknown value '{value}'");
            Err(CoercionError { stage: CoercionStage::Serialize, message }.into())
        }
    }
}
