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
//! next to `field_resolver`, and waits for the cells that it needs. With `@defer`, the fields of other delivery groups are
//! not completed here; they are left as tasks (see `group`) in the `work` of the `CompletedValue`.
use std::future::Future;
use std::sync::{Arc, OnceLock};

use apollo_compiler::ast::{OperationType, Type};
use apollo_compiler::schema::{EnumType, ExtendedType};
use cortenql_errors::error::{Error, InvalidArgumentError};
use cortenql_graphql::scalars::{scalar_type, value_text, CoercionError, CoercionStage};
use futures_util::future::{join_all, BoxFuture, FutureExt};
use serde_json::Value as JsonValue;

use crate::api::engine_value::EngineValue;
use crate::api::graphql_error::GraphQLError;
use crate::api::JsonMap;
use crate::runtime::errors::{FieldCompletionError, NonNullableFieldWasNullError};
use crate::runtime::execution::collect_fields::{Collected, CollectedField, CollectedFields};
use crate::runtime::execution::context::RequestState;
use crate::runtime::execution::field_helpers::{
    collect_fields, internal_error, needs_new_stack, result_or_failure_key,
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
use crate::runtime::value::Outcome;
use crate::runtime::value::Value;

/// A part of the response, or why there is none.
///
/// After a failure that is among the errors of the response (see [`is_reported`]), the nearest nullable value around
/// it is null. Any other failure, such as a mistake in the engine or a cancellation, ends the operation.
pub type Completed = Outcome<CompletedValue>;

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
/// Whether the errors of the response say what this failure is about.
pub(crate) fn is_reported(failure: &Error) -> bool {
    failure.is::<NonNullableFieldWasNullError>() || failure.is::<FieldCompletionError>()
}

/// Completes the current object, as soon as the fields that it needs now are there.
///
/// It waits until the object is resolved, and normally also until all its fields are fetched (see
/// `waits_for_all_fields`). The value is a JSON object, or null if the object resolved to null. It fails with a
/// `FieldCompletionError` if the object failed to resolve, if a non-null field of it is null, or if a subscription
/// uses an enabled `@defer`; the errors are then in the accumulator.
///
/// The future is in a box, because objects are in objects: a future cannot contain itself.
pub fn complete_object(parameters: &Arc<ExecutionParameters>) -> BoxFuture<'_, Completed> {
    Box::pin(async move {
        #[cfg(test)]
        parameters.request.probe.step(Step::CompleteObject, parameters)?;
        let object = &parameters.current_object_engine_result;
        let collected = collect_fields(object.object_type(), parameters)?;

        match object.resolution().wait().await {
            Ok(LazyResolutionResult::Value) => {}
            Ok(LazyResolutionResult::Null) => return Ok(CompletedValue::default()),
            Err(failure) => {
                let errors = handle_failure(&failure, parameters)?;
                parameters.plan.error_accumulator.add_all(errors.clone());
                return Err(FieldCompletionError { errors, cause: Some(failure) }.into());
            }
        }
        if waits_for_all_fields(parameters, &collected)? {
            object.fields_resolved().wait().await?;
        }
        refuse_defer_in_subscription(parameters, &collected)?;
        complete_collected(parameters, &collected).await
    })
}

/// Fails if the operation is a subscription and a `@defer` in it is enabled.
fn refuse_defer_in_subscription(parameters: &ExecutionParameters, collected: &Collected) -> Outcome<()> {
    let is_subscription = parameters.constants.operation.operation_type == OperationType::Subscription;
    let Some(defer) = collected.enabled_defer.as_ref().filter(|_| is_subscription) else { return Ok(()) };
    let location = parameters.plan.query_plan.fragments.source.source_location(defer.location());
    let error = GraphQLError {
        locations: Some(location.into_iter().collect()),
        path: Some(parameters.step_info.path.clone()),
        ..GraphQLError::new(SUBSCRIPTION_DEFER_MESSAGE)
    };
    parameters.plan.error_accumulator.add(error.clone());
    Err(FieldCompletionError { errors: vec![error], cause: None }.into())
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
        let is_deferred = field.occurrences.iter().any(|occurrence| occurrence.defer_usage.is_some());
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
    let definition = parameters.request.active_schema.schema().type_field(object_type, field.field_name());
    let definition = definition
        .map_err(|_| internal_error(format!("Unknown field '{}' for type {object_type}", field.field_name())))?;
    Ok(definition.ty.is_non_null())
}

/// Completes the fields of the current group, and prepares tasks for the others (section 6.5 of the
/// incremental delivery proposal). Without `@defer` in reach, it completes all fields.
async fn complete_collected(parameters: &Arc<ExecutionParameters>, collected: &Collected) -> Completed {
    if !collected.requires_execution_plan(&parameters.defer_usages) {
        return complete_fields(parameters, &collected.fields).await;
    }
    let defer_map = new_defer_map(&collected.new_defer_usages, &parameters.step_info.path, &parameters.defer_map);
    let parameters = Arc::new(ExecutionParameters { defer_map, ..ExecutionParameters::clone(parameters) });
    let plan = ExecutionPlan::new(&collected.fields, &parameters.defer_usages);
    let CompletedValue { json, work: below } = complete_fields(&parameters, &plan.fields).await?;
    let mut work = execution_groups(&parameters, plan.new_groups)?;
    work.extend(below);
    Ok(CompletedValue { json, work })
}

/// Completes these fields of the current object and makes an object of them, in their order. Fields that are in memory
/// are read from there. Fails with the first failure among the fields.
pub(crate) async fn complete_fields(parameters: &Arc<ExecutionParameters>, fields: &CollectedFields) -> Completed {
    let mut object = JsonMap::with_capacity(fields.len());
    let mut names = Vec::new();
    let mut others = Vec::new();
    let plain = PlainObject::new(parameters);
    for (name, field) in fields {
        if let Some(plain) = plain.as_ref().filter(|plain| plain.has(field)) {
            if let Some(json) = plain.read(field) {
                object.insert(name.to_string(), json);
                continue;
            }
            fetch_plain_field(parameters, field)?;
        }
        // Keeps the place of the field.
        object.insert(name.to_string(), JsonValue::Null);
        names.push(name);
        others.push(complete_field(parameters, field));
    }
    let mut work = Work::new();
    for (name, value) in names.into_iter().zip(complete_all(others).await?) {
        object.insert(name.to_string(), value.json);
        work.extend(value.work);
    }
    Ok(CompletedValue { json: JsonValue::Object(object), work })
}

/// Completes the fields of an object or the items of a list, all at the same time. Fails with the first failure.
///
/// If one has failed already, it does not wait for the others. Otherwise it waits for all, so that the response has
/// the errors of each.
async fn complete_all(
    parts: impl IntoIterator<Item = impl Future<Output = Completed>>,
) -> Outcome<Vec<CompletedValue>> {
    let first_failure = OnceLock::new();
    let mut all = join_all(parts.into_iter().map(|part| async {
        let completed = part.await;
        if let Err(failure) = &completed {
            let _ = first_failure.set(failure.clone());
        }
        completed.ok()
    }));
    let completed = match (&mut all).now_or_never() {
        Some(completed) => completed,
        None if first_failure.get().is_some() => Vec::new(),
        None => all.await,
    };
    match first_failure.get() {
        Some(failure) => Err(failure.clone()),
        None => Ok(completed.into_iter().flatten().collect()),
    }
}

/// Completes a field of the current object, with its access check. A field that was skipped is null without an error,
/// since the one that failed before it has the error.
async fn complete_field(object_parameters: &Arc<ExecutionParameters>, field: &Arc<CollectedField>) -> Completed {
    let object = &object_parameters.current_object_engine_result;
    let parameters = object_parameters.for_field(field)?;
    let key = result_or_failure_key(&parameters, field);
    let (raw, check) = (object.get_value(&key, RAW_VALUE_SLOT), object.get_value(&key, ACCESS_CHECK_SLOT));
    let raw = raw.wait().await;
    if let Ok(SlotValue::Skipped) = raw {
        return Ok(CompletedValue::default());
    }
    let result = checked_result(raw, check, &parameters).await?;
    #[cfg(test)]
    parameters.request.probe.step(Step::CompleteField, &parameters)?;
    complete_value(field, &parameters, &result).await
}

/// Whether the current object becomes null because of this field, which has to be fetched.
///
/// Completes the field for that, but drops the result: its errors are recorded and reported when the object is
/// completed.
pub(crate) async fn makes_object_null(
    parameters: &Arc<ExecutionParameters>,
    field: &Arc<CollectedField>,
) -> Outcome<bool> {
    if !is_non_null(parameters, field)? {
        return Ok(false);
    }
    // The failure is reported when the object is completed, and not twice.
    let error_handler = Arc::default();
    let constants = Constants { error_handler, ..Constants::clone(&parameters.constants) };
    let plan = PlanParameters { error_accumulator: Arc::default(), ..PlanParameters::clone(&parameters.plan) };
    let trial = ExecutionParameters { constants: Arc::new(constants), ..(*parameters.with_plan(plan)).clone() };
    match complete_field(&Arc::new(trial), field).await {
        Ok(_) => Ok(false),
        Err(failure) if is_reported(&failure) => Ok(true),
        Err(failure) => Err(failure),
    }
}

/// The result of a field or an item, after its access check. A failure becomes a result with errors.
///
/// A client without access only learns that. If the field failed as well, its failure goes to the error handler,
/// which can report it, but not into the response.
async fn checked_result(
    raw: Outcome<SlotValue>,
    check: Value<SlotValue>,
    parameters: &Arc<ExecutionParameters>,
) -> Outcome<Arc<FieldResolutionResult>> {
    let result = raw.and_then(raw_result);
    let denial = match check {
        Value::Ready(SlotValue::Null) => None,
        check => check_failure(check.wait().await),
    };
    let failure = match (denial, result) {
        (None, Ok(result)) => return Ok(result),
        (None, Err(failure)) => failure,
        (Some(denial), result) => {
            if let Err(failure) = loaded(result).await {
                handle_failure(&failure, parameters)?;
            }
            denial
        }
    };
    let errors = handle_failure(&failure, parameters)?;
    Ok(Arc::new(FieldResolutionResult::from_errors(errors)))
}

/// Waits until it is known whether the result failed. An object can fail later than the field that it is in.
async fn loaded(result: Outcome<Arc<FieldResolutionResult>>) -> Outcome<()> {
    if let EngineResult::Object(object) = &result?.engine_result {
        object.resolution().wait().await?;
    }
    Ok(())
}

/// The errors that the handler of the operation makes of a failure.
fn handle_failure(failure: &Error, parameters: &Arc<ExecutionParameters>) -> Outcome<Vec<GraphQLError>> {
    // There are none if they are what is invalid.
    let arguments = parameters.step_info.arguments().unwrap_or_default();
    let environment = DataFetchingEnvironment::new(parameters, arguments)?;
    Ok(parameters.constants.error_handler.handle(failure, &environment))
}

/// Adds the failure to the errors of the response, with the path and location of the field. Gives it
/// back as a `FieldCompletionError`.
fn record_failure(failure: Error, parameters: &ExecutionParameters, field: &CollectedField) -> Error {
    let failure = FieldCompletionError::at(failure, field_location(parameters, field), parameters);
    parameters.plan.error_accumulator.add_all(failure.errors.clone());
    failure.into()
}

/// Completes the value of a field, or an item of it: a leaf, a list or an object. Adds the errors of the
/// result to the response, and applies the non-null rule of the type at this place.
async fn complete_value(
    field: &Arc<CollectedField>,
    parameters: &Arc<ExecutionParameters>,
    result: &FieldResolutionResult,
) -> Completed {
    parameters.plan.error_accumulator.add_all(result.errors.iter().cloned());
    let completed = match &result.engine_result {
        EngineResult::Null => Ok(CompletedValue::default()),
        EngineResult::Leaf(value) => match complete_leaf(parameters, value) {
            Ok(value) => Ok(value.into()),
            Err(failure) => Err(record_failure(failure, parameters, field)),
        },
        EngineResult::List(cells) => complete_list(field, parameters, cells).await,
        EngineResult::PlainList(list) => complete_plain_list(field, parameters, list, &result.original_source).await,
        EngineResult::Object(object) if is_hidden(parameters, object) => {
            let message = "The client gets no value here, because its schema does not have the type of the object";
            Err(record_failure(Error::message(message), parameters, field))
        }
        EngineResult::Object(object) => complete_nested_object(field, parameters, object, result).await,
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
fn validate_non_null(parameters: &ExecutionParameters, completed: Completed) -> Completed {
    let is_non_null = parameters.step_info.current_type.is_non_null();
    let propagates_nulls = parameters.constants.operation.propagates_nulls || parameters.is_child_plan;
    let value = match completed {
        Err(failure) if is_reported(&failure) && !(is_non_null && propagates_nulls) => CompletedValue::default(),
        completed => completed?,
    };
    if !is_non_null || !value.json.is_null() {
        return Ok(value);
    }
    let failure = NonNullableFieldWasNullError { step_info: parameters.step_info.clone() };
    parameters.plan.error_accumulator.add(failure.to_graphql_error());
    match propagates_nulls {
        true => Err(failure.into()),
        false => Ok(value),
    }
}

/// Writes a list straight into the response if that is possible. Otherwise, completes its items one by one.
async fn complete_plain_list(
    field: &Arc<CollectedField>,
    parameters: &Arc<ExecutionParameters>,
    list: &Arc<PlainList>,
    value: &EngineValue,
) -> Completed {
    if let Some(plain) = PlainValue::new(parameters, field) {
        if let Some(json) = plain.write(value) {
            return Ok(json.into());
        }
        // Nothing was started for the items if they looked right.
        fetch_plain_list(parameters, field, list)?;
    }
    if let Some(answer) = list.answer_of(field) {
        if let Some(json) = answer.wait().await {
            return Ok(json.into());
        }
        // Something was wrong, or another place with the same list has the answer already.
        fetch_plain_list(parameters, field, list)?;
    }
    complete_list(field, parameters, &list.cells()?).await
}

/// Completes the items of a list, each with its own access check, and waits for all of them. Fails if a
/// non-null item is null or failed.
///
/// The future is in a box, because lists can be in lists.
fn complete_list<'a>(
    field: &'a Arc<CollectedField>,
    parameters: &'a Arc<ExecutionParameters>,
    cells: &'a [FieldCell],
) -> BoxFuture<'a, Completed> {
    let items = cells.iter().enumerate().map(move |(index, cell)| async move {
        let parameters = parameters.for_list_item(index)?;
        let (raw, check) = (cell.get_value(RAW_VALUE_SLOT), cell.get_value(ACCESS_CHECK_SLOT));
        let item = checked_result(raw.wait().await, check, &parameters).await?;
        complete_value(field, &parameters, &item).await
    });
    Box::pin(async move {
        let mut list = Vec::with_capacity(cells.len());
        let mut work = Work::new();
        for item in complete_all(items).await? {
            list.push(item.json);
            work.extend(item.work);
        }
        Ok(CompletedValue { json: JsonValue::Array(list), work })
    })
}

/// Whether the schema of the client does not have this object here: its type, or that this is one of the types of the
/// interface or union. Resolvers work with the full schema, so they can return it, and read it from `ctx.mutation`.
fn is_hidden(parameters: &ExecutionParameters, object: &ObjectEngineResult) -> bool {
    let RequestState { scoped_schema, active_schema, .. } = &*parameters.request;
    let (declared, actual) = (parameters.step_info.current_type.inner_named_type(), &object.object_type().name);
    let schema = scoped_schema.schema();
    let is_scoped = scoped_schema != active_schema && !parameters.is_child_plan;
    is_scoped && declared != actual && !schema.is_subtype(declared, actual)
}

/// Completes the object that a field or item resolved to. For a `@parent` field, that is the object around
/// the current one, with the parameters that it was fetched with.
async fn complete_nested_object(
    field: &CollectedField,
    parameters: &Arc<ExecutionParameters>,
    object: &ObjectEngineResult,
    result: &FieldResolutionResult,
) -> Completed {
    let object_parameters = match ParentFieldValue::of(&result.original_source) {
        Some(parent) => parameters.for_parent_field_traversal(field, &parent.parameters)?,
        None => parameters.for_object_traversal(field, object, &result.original_source)?,
    };
    if !needs_new_stack(parameters) {
        return complete_object(&object_parameters).await;
    }
    let completed = async move { complete_object(&object_parameters).await };
    parameters.constants.scope.start_on_new_stack(completed).wait().await
}

/// Serializes a scalar or enum value for the response. Fails if the value has no JSON form, or if the
/// type does not accept it.
fn complete_leaf(parameters: &ExecutionParameters, value: &EngineValue) -> Outcome<JsonValue> {
    let (Type::Named(name) | Type::NonNullNamed(name)) = &parameters.step_info.current_type else {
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
