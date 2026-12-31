//! Makes the response from the objects (section 6.4.3 of the GraphQL specification).
//!
//! `complete_object` starts at an object and goes down. For each field of the response it waits for the value and the
//! access check in the cell of the object, turns failures into errors, serializes leaves, and completes lists and nested
//! objects in the same way. A failure, or a null where the schema allows none, makes the nearest nullable value around
//! it null.
//!
//! It never starts to resolve anything. With `@defer`, the fields of other delivery groups are not completed here; they
//! are left as tasks (see `group`) in the `work` of the `CompletedValue`.
use std::future::Future;
use std::sync::Arc;

use apollo_compiler::ast::{OperationType, Type};
use apollo_compiler::schema::{EnumType, ExtendedType};
use apollo_compiler::Name;
use cortenql_errors::error::{Error, InvalidArgumentError};
use cortenql_graphql::scalars::{scalar_type, value_text, CoercionError, CoercionStage};
use futures_util::future::{BoxFuture, FutureExt};
use serde_json::Value as JsonValue;

use crate::api::checker_result::CheckerResult;
use crate::api::engine_value::EngineValue;
use crate::api::graphql_error::GraphQLError;
use crate::api::result_path::ResultPath;
use crate::api::JsonMap;
use crate::runtime::errors::{
    FailedField, FieldCompletionError, NonNullableFieldWasNullError, ResolverOutputMissingFieldError,
};
use crate::runtime::execution::check::combined;
use crate::runtime::execution::demand::{Demand, Response, ResponseField, ResponseFields};
use crate::runtime::execution::error_accumulator::ErrorAccumulator;
use crate::runtime::execution::group::{execution_groups, Work};
use crate::runtime::execution::internal_error;
use crate::runtime::execution::object::{FieldValue, Object, Resolved, LEVELS_PER_STACK};
use crate::runtime::execution::operation::Operation;
use crate::runtime::execution::request::RequestState;
use crate::runtime::incremental::defer::{new_defer_map, DeferMap, DeferUsageSet, ExecutionPlan};
use crate::runtime::incremental::directive_validation::SUBSCRIPTION_DEFER_MESSAGE;
use crate::runtime::value::Outcome;

/// A part of the response, or why there is none.
///
/// After a failure that is among the errors of the response (see [`is_reported`]), the nearest nullable value around
/// it is null. Any other failure, such as a mistake in the engine or a cancellation, ends the operation.
pub type Completed = Outcome<CompletedValue>;

/// A completed value with the work that `@defer` leaves below it.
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

/// What stays the same while one response, or one deferred part of it, is made.
#[derive(Clone)]
pub struct Completion {
    /// The operation whose response it is.
    pub operation: Arc<Operation>,
    /// The kind of the operation.
    pub operation_type: OperationType,
    /// Collects the errors.
    pub errors: Arc<ErrorAccumulator>,
    /// Whether the response goes to the client, which does not see all of the schema.
    pub is_for_client: bool,
    /// Whether this only finds out if a field makes the object around it null. Then no failure is reported.
    pub is_trial: bool,
    /// Whether parts of the result can come later.
    pub can_deliver_in_parts: bool,
}

/// An object at one place of the response.
#[derive(Clone)]
pub struct ObjectInResponse {
    /// The object. It can also be in other places.
    pub object: Object,
    /// What the client selects of it.
    pub demand: Arc<Demand>,
    /// Where it is in the response.
    pub path: ResultPath,
    /// The `@defer`s that the current fields are delivered with. Empty for the first result.
    pub defer_usages: Arc<DeferUsageSet>,
    /// The groups of the `@defer`s around the object.
    pub defer_map: DeferMap,
}

/// A field, or an item of the list in it, at one place of the response.
struct Spot<'a> {
    /// The object that the field is on.
    around: &'a ObjectInResponse,
    field: &'a ResponseField,
    ty: &'a Type,
    /// The place of the object or the list around it.
    path_around: &'a ResultPath,
    /// The list that this is an item of.
    list: Option<ListAround<'a>>,
}
struct ListAround<'a> {
    ty: &'a Type,
    index: usize,
}
impl Spot<'_> {
    /// Where the value is in the response. Only made if somebody needs it.
    fn path(&self) -> ResultPath {
        match &self.list {
            Some(list) => self.path_around.segment(list.index),
            None => self.path_around.segment(self.field.name.as_str()),
        }
    }
}

/// Whether an object of a mutation becomes null because of this field, which has run. Waits for everything below the
/// field that is not deferred.
///
/// Completes the field for that, but drops the result: its errors are recorded and reported when the object is completed.
pub async fn makes_object_null(object: &Object, field: &ResponseField) -> bool {
    let completion = Completion {
        operation: object.operation().clone(),
        operation_type: OperationType::Mutation,
        errors: Arc::default(),
        is_for_client: false,
        is_trial: true,
        can_deliver_in_parts: object.operation().request.incremental_execution_enabled,
    };
    let around = ObjectInResponse {
        object: object.clone(),
        demand: Arc::default(),
        path: object.path().clone(),
        defer_usages: Arc::default(),
        defer_map: DeferMap::default(),
    };
    wait_for_all_below(object.clone(), field, completion.can_deliver_in_parts).await;
    let completed = completion.complete_field(&around, field).await;
    completed.is_err() && field.definition.ty.is_non_null()
}

/// Waits for a field and everything that the client wants below it, also where access is denied or something failed.
/// Without `is_deferring`, `@defer` has no effect.
///
/// The future is in a box, because objects are in objects.
fn wait_for_all_below(object: Object, field: &ResponseField, is_deferring: bool) -> BoxFuture<'_, ()> {
    Box::pin(async move {
        let Ok(cell) = object.cell(&field.key) else { return };
        let Ok(value) = cell.value().await else { return };
        let mut objects = Vec::new();
        add_objects(value, &mut objects);
        for object in objects {
            // A mistake in the selections shows when the object is completed.
            let Ok(response) = field.below.response(&object.operation().request, object.object_type()) else { return };
            for field in response.fields.values() {
                let is_deferred = field.occurrences.iter().all(|occurrence| occurrence.defer_usage.is_some());
                if !(is_deferring && is_deferred) {
                    wait_for_all_below(object.clone(), field, is_deferring).await;
                }
            }
        }
    })
}
/// The objects in a value, also those in its lists.
fn add_objects(value: &FieldValue, objects: &mut Vec<Object>) {
    match &value.resolved {
        Resolved::Object(object) => objects.push(object.clone()),
        Resolved::List(items) => items.iter().flatten().for_each(|item| add_objects(item, objects)),
        Resolved::Null | Resolved::Skipped | Resolved::Leaf => {}
    }
}

impl Completion {
    /// Completes an object, as soon as the fields that it needs now are there.
    ///
    /// The value is a JSON object, or null if there is no object. It fails with a `FieldCompletionError` if the object
    /// failed to load, if a non-null field of it is null, or if a subscription uses an enabled `@defer`; the errors are
    /// then in the accumulator.
    ///
    /// The future is in a box, because objects are in objects: a future cannot contain itself.
    pub fn complete_object<'a>(&'a self, here: &'a ObjectInResponse) -> BoxFuture<'a, Completed> {
        Box::pin(async move {
            let object = &here.object;
            let response = here.demand.response(&self.operation.request, object.object_type())?;
            if self.waits_for_all_fields(here, &response) {
                for field in response.fields.values() {
                    object.cell(&field.key)?.value().await;
                }
            }
            self.refuse_defer_in_subscription(here, &response)?;
            self.complete_response(here, &response).await
        })
    }

    /// Fails if the operation is a subscription and a `@defer` in it is enabled.
    fn refuse_defer_in_subscription(&self, here: &ObjectInResponse, response: &Response) -> Outcome<()> {
        let is_subscription = self.operation_type == OperationType::Subscription;
        let Some(defer) = response.enabled_defer.as_ref().filter(|_| is_subscription) else { return Ok(()) };
        let fragments = here.demand.parts.first().map(|part| part.origin.fragments.clone()).unwrap_or_default();
        let error = GraphQLError {
            locations: Some(fragments.source_location(defer.location()).into_iter().collect()),
            path: Some(here.path.clone()),
            ..GraphQLError::new(SUBSCRIPTION_DEFER_MESSAGE)
        };
        self.errors.add(error.clone());
        Err(FieldCompletionError { errors: vec![error], cause: None }.into())
    }

    /// Whether completion waits until all fields of the object are there. Otherwise, each field is completed when it is
    /// there.
    ///
    /// Always true if there is only one result. Otherwise, the fields of another group must not hold up this one, and a
    /// failed non-null field should make the object null without a wait for the others.
    fn waits_for_all_fields(&self, here: &ObjectInResponse, response: &Response) -> bool {
        if !self.can_deliver_in_parts {
            return true;
        }
        let has_defer =
            response.has_deferred_fields || !response.new_defer_usages.is_empty() || !here.defer_usages.is_empty();
        !has_defer && !response.fields.values().any(|field| field.definition.ty.is_non_null())
    }

    /// Completes the fields of the current group, and prepares tasks for the others (section 6.5 of the
    /// incremental delivery proposal). Without `@defer` in reach, it completes all fields.
    async fn complete_response(&self, here: &ObjectInResponse, response: &Response) -> Completed {
        let has_groups =
            response.has_deferred_fields || !response.new_defer_usages.is_empty() || !here.defer_usages.is_empty();
        if !has_groups {
            return self.complete_fields(here, &response.fields).await;
        }
        let defer_map = new_defer_map(&response.new_defer_usages, &here.path, &here.defer_map);
        let here = ObjectInResponse { defer_map, ..here.clone() };
        let plan = ExecutionPlan::new(&response.fields, &here.defer_usages);
        let CompletedValue { json, work: below } = self.complete_fields(&here, &plan.fields).await?;
        let mut work = execution_groups(self, &here, plan.new_groups)?;
        work.extend(below);
        Ok(CompletedValue { json, work })
    }

    /// Completes these fields of an object and makes a JSON object of them, in their order. Fails with the first failure
    /// among the fields.
    pub(crate) async fn complete_fields(&self, here: &ObjectInResponse, fields: &ResponseFields) -> Completed {
        let mut object = JsonMap::with_capacity(fields.len());
        let mut others = Vec::new();
        for (name, field) in fields {
            let json = self.known_value(here, field)?;
            if json.is_none() {
                others.push(field);
            }
            // The others are put into their places below.
            object.insert(name.to_string(), json.unwrap_or_default());
        }
        let mut work = Work::new();
        let completed = complete_all(others.iter().map(|field| self.complete_field(here, field))).await?;
        for (field, value) in others.iter().zip(completed) {
            object.insert(field.name.to_string(), value.json);
            work.extend(value.work);
        }
        Ok(CompletedValue { json: JsonValue::Object(object), work })
    }

    /// The JSON of a field if there is nothing to wait for, to check or to report: it is a leaf or an allowed null
    /// without an access check, and its value is there. Most fields are like that.
    fn known_value(&self, around: &ObjectInResponse, field: &ResponseField) -> Outcome<Option<JsonValue>> {
        let cell = around.object.cell(&field.key)?;
        let Some(value) = cell.unguarded_value().filter(|value| value.missing.is_none()) else { return Ok(None) };
        let ty = &field.definition.ty;
        let json = match value.resolved {
            Resolved::Null => Some(JsonValue::Null),
            Resolved::Leaf => self.complete_leaf(ty, &value.raw).ok(),
            Resolved::Skipped | Resolved::Object(_) | Resolved::List(_) => None,
        };
        Ok(json.filter(|json| !(json.is_null() && ty.is_non_null())))
    }

    /// Completes a field, with its access check. A field that was skipped is null without an error, since the one that
    /// failed before it has the error.
    async fn complete_field(&self, around: &ObjectInResponse, field: &ResponseField) -> Completed {
        let spot = Spot { around, field, ty: &field.definition.ty, path_around: &around.path, list: None };
        let cell = around.object.cell(&field.key)?;
        let value = cell.value().await;
        if matches!(value, Ok(FieldValue { resolved: Resolved::Skipped, .. })) {
            return Ok(CompletedValue::default());
        }
        let check = cell.check().await;
        self.complete_checked(&spot, check, value).await
    }

    /// Completes a value after its access check, and applies the non-null rule of the type at this place.
    ///
    /// A client without access only learns that. If the field failed as well, its failure goes to the error handler,
    /// which can report it, but not into the response.
    async fn complete_checked(
        &self,
        spot: &Spot<'_>,
        check: Outcome<Option<CheckerResult>>,
        value: &Outcome<FieldValue>,
    ) -> Completed {
        let checked = match check {
            Ok(check) => combined(check, value).await,
            Err(failure) => Err(failure),
        };
        let denial = match checked {
            Ok(CheckerResult::Success) => None,
            Ok(CheckerResult::Error(error)) => Some(error.error()),
            Err(failure) => Some(failure),
        };
        let completed = match (denial, value) {
            (None, Ok(value)) => self.complete_value(spot, value).await,
            (None, Err(failure)) => {
                self.errors.add_all(self.handle(failure, spot));
                Ok(CompletedValue::default())
            }
            (Some(denial), value) => {
                match (loaded(value).await, value) {
                    (Err(failure), Ok(FieldValue { resolved: Resolved::Object(object), .. })) => {
                        self.handle_not_loaded(&failure, spot, object);
                    }
                    (Err(failure), _) => {
                        self.handle(&failure, spot);
                    }
                    (Ok(()), _) => {}
                }
                self.errors.add_all(self.handle(&denial, spot));
                Ok(CompletedValue::default())
            }
        };
        self.validate_non_null(spot, completed)
    }

    /// The errors that the handler makes of a failure.
    fn handle(&self, failure: &Error, spot: &Spot) -> Vec<GraphQLError> {
        match self.is_trial {
            true => Vec::new(),
            false => self.operation.request.error_handler.handle(failure, &self.failed_field(spot)),
        }
    }
    /// The same for an object that could not be loaded. Its own type then counts as the type with the failure.
    fn handle_not_loaded(&self, failure: &Error, spot: &Spot, object: &Object) -> Vec<GraphQLError> {
        if self.is_trial {
            return Vec::new();
        }
        let field = FailedField { parent_type: &object.object_type().name, ..self.failed_field(spot) };
        self.operation.request.error_handler.handle(failure, &field)
    }
    fn failed_field<'a>(&'a self, spot: &'a Spot<'_>) -> FailedField<'a> {
        let first = &spot.field.occurrences[0];
        FailedField {
            request: &self.operation.request,
            operation_name: self.operation.client_name.as_deref(),
            parent_type: &spot.around.object.object_type().name,
            definition: &spot.field.definition,
            path: spot.path(),
            location: first.origin.fragments.source_location(first.field.location()),
        }
    }
    /// Adds the failure to the errors of the response, with the path and location of the field. Gives it
    /// back as a `FieldCompletionError`.
    fn record_failure(&self, failure: Error, spot: &Spot) -> Error {
        if self.is_trial {
            return FieldCompletionError { errors: Vec::new(), cause: Some(failure) }.into();
        }
        let failure = FieldCompletionError::at(failure, &self.failed_field(spot));
        self.errors.add_all(failure.errors.clone());
        failure.into()
    }

    /// Completes a leaf, a list or an object.
    async fn complete_value(&self, spot: &Spot<'_>, value: &FieldValue) -> Completed {
        match &value.resolved {
            Resolved::Null | Resolved::Skipped => {
                let request = &self.operation.request;
                let is_error = request.missing_field_errors_enabled && spot.around.object.is_from_resolver();
                if let Some(missing) = value.missing.as_ref().filter(|_| is_error) {
                    let code = JsonValue::from(ResolverOutputMissingFieldError::GRAPHQL_ERROR_CODE);
                    let extensions = Some(JsonMap::from_iter([("code".to_owned(), code)]));
                    let error = self.failed_field(spot).error(missing.to_string());
                    self.errors.add(GraphQLError { extensions, ..error });
                }
                Ok(CompletedValue::default())
            }
            Resolved::Leaf => match self.complete_leaf(spot.ty, &value.raw) {
                Ok(value) => Ok(value.into()),
                Err(failure) => Err(self.record_failure(failure, spot)),
            },
            Resolved::List(items) => self.complete_list(spot, items).await,
            Resolved::Object(object) if self.is_hidden(spot, object) => {
                let message = "The client gets no value here, because its schema does not have the type of the object";
                Err(self.record_failure(Error::message(message), spot))
            }
            Resolved::Object(object) => self.complete_nested_object(spot, object).await,
        }
    }

    /// Applies the non-null rule. At a nullable type, a failure becomes null. At a non-null type, a null adds
    /// an error and fails, so that it goes on to the next value that can be null. If the operation turned off
    /// null propagation, a failure becomes null here too, and the null stays where it is.
    ///
    /// The error of a failure was added where it failed.
    fn validate_non_null(&self, spot: &Spot, completed: Completed) -> Completed {
        let is_non_null = spot.ty.is_non_null();
        let value = match completed {
            Err(failure) if is_reported(&failure) && !(is_non_null && self.operation.propagates_nulls) => {
                CompletedValue::default()
            }
            completed => completed?,
        };
        if !is_non_null || !value.json.is_null() {
            return Ok(value);
        }
        let around = match &spot.list {
            Some(list) => list.ty.clone().nullable(),
            None => Type::Named(spot.around.object.object_type().name.clone()),
        };
        let failure = NonNullableFieldWasNullError { path: spot.path(), ty: spot.ty.clone().nullable(), around };
        self.errors.add(failure.to_graphql_error());
        match self.operation.propagates_nulls {
            true => Err(failure.into()),
            false => Ok(value),
        }
    }

    /// Completes the items of a list, each with its own access check. Fails if a non-null item is null or failed.
    ///
    /// The future is in a box, because lists can be in lists.
    fn complete_list<'a>(&'a self, spot: &'a Spot<'_>, items: &'a [Outcome<FieldValue>]) -> BoxFuture<'a, Completed> {
        Box::pin(async move {
            let path_around = &spot.path();
            let complete_item = |(index, item): (usize, &'a Outcome<FieldValue>)| async move {
                let Spot { around, field, ty, .. } = spot;
                let list = Some(ListAround { ty, index });
                let spot = Spot { around, field, ty: ty.item_type(), path_around, list };
                self.complete_checked(&spot, Ok(None), item).await
            };
            let mut list = Vec::with_capacity(items.len());
            let mut work = Work::new();
            let items = items.iter().enumerate().map(complete_item);
            for item in complete_all(items).await? {
                list.push(item.json);
                work.extend(item.work);
            }
            Ok(CompletedValue { json: JsonValue::Array(list), work })
        })
    }

    /// Completes the object that a field or item resolved to.
    async fn complete_nested_object(&self, spot: &Spot<'_>, object: &Object) -> Completed {
        match object.source().await {
            Ok(EngineValue::Null) => return Ok(CompletedValue::default()),
            Ok(_) => {}
            Err(failure) => {
                let errors = self.handle_not_loaded(failure, spot, object);
                self.errors.add_all(errors.clone());
                return Err(FieldCompletionError { errors, cause: Some(failure.clone()) }.into());
            }
        }
        let here = ObjectInResponse {
            object: object.clone(),
            demand: spot.field.below.clone(),
            path: spot.path(),
            ..spot.around.clone()
        };
        if !here.path.level().is_multiple_of(LEVELS_PER_STACK) {
            return self.complete_object(&here).await;
        }
        let completion = self.clone();
        let completed = async move { completion.complete_object(&here).await };
        self.operation.scope.start_on_new_stack(completed).wait().await
    }

    /// Whether the schema of the client does not have this object here: its type, or that this is one of the types of the
    /// interface or union. Resolvers work with the full schema, so they can return it.
    fn is_hidden(&self, spot: &Spot, object: &Object) -> bool {
        let RequestState { scoped_schema, active_schema, .. } = &*self.operation.request;
        let (declared, actual) = (spot.ty.inner_named_type(), &object.object_type().name);
        let is_scoped = scoped_schema != active_schema && self.is_for_client;
        is_scoped && declared != actual && !scoped_schema.schema().is_subtype(declared, actual)
    }

    /// Serializes a scalar or enum value for the response. Fails if the value has no JSON form, or if the
    /// type does not accept it.
    fn complete_leaf(&self, ty: &Type, value: &EngineValue) -> Outcome<JsonValue> {
        let (Type::Named(name) | Type::NonNullNamed(name)) = ty else {
            return Err(internal_error("Expected a leaf type"));
        };
        let Some(json) = value.to_json() else {
            let message = format!("Can't serialize value of type '{name}'");
            return Err(CoercionError { stage: CoercionStage::Serialize, message }.into());
        };
        let RequestState { scoped_schema, active_schema, .. } = &*self.operation.request;
        match active_schema.schema().types.get(name) {
            Some(ExtendedType::Enum(definition)) => {
                let json = complete_enum(definition, json)?;
                let is_visible = matches!(scoped_schema.schema().types.get(name),
                    Some(ExtendedType::Enum(visible)) if json.as_str().is_some_and(|value| visible.values.contains_key(value)));
                if !is_visible && self.is_for_client {
                    let message =
                        "The client gets no value here, because its schema does not have this value of the enum";
                    return Err(Error::message(message));
                }
                Ok(json)
            }
            _ => scalar_type(name).serialize(&json),
        }
    }
}

/// Completes the fields of an object or the items of a list, one after the other. Their values are made at the same time
/// anyway, so this only waits for them. Fails with the first failure.
async fn complete_all(
    parts: impl ExactSizeIterator<Item = impl Future<Output = Completed>>,
) -> Outcome<Vec<CompletedValue>> {
    let mut all = Vec::with_capacity(parts.len());
    let mut first_failure = None;
    for part in parts {
        if first_failure.is_some() {
            // The response still has the errors of those that do not have to wait.
            let _ = part.now_or_never();
            continue;
        }
        match part.await {
            Ok(completed) => all.push(completed),
            Err(failure) => first_failure = Some(failure),
        }
    }
    first_failure.map_or(Ok(all), Err)
}

/// Waits until it is known whether the value failed. An object can fail later than the field that it is in.
async fn loaded(value: &Outcome<FieldValue>) -> Outcome<()> {
    match value {
        Ok(FieldValue { resolved: Resolved::Object(object), .. }) => object.source().await.clone().map(drop),
        Ok(_) => Ok(()),
        Err(failure) => Err(failure.clone()),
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
            let (name, value): (&Name, _) = (&definition.name, value_text(other));
            let message = format!("Invalid input for enum '{name}'. Unknown value '{value}'");
            Err(CoercionError { stage: CoercionStage::Serialize, message }.into())
        }
    }
}
