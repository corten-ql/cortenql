//! Resolves the fields of objects.
//!
//! A field is active if it has a resolver. Then it runs on its own. All others are passive: their values are in what a
//! resolver returned for the object, so all of them together are read as soon as that is there.
use std::sync::Arc;

use cortenql_errors::error::Error;
use cortenql_graphql::extensions::is_parent_field;
use cortenql_graphql::source_location::SourceLocation;
use futures_util::future::join_all;
use serde_json::Value as JsonValue;

use crate::api::caller::Caller;
use crate::api::checker_result::CheckerResult;
use crate::api::engine_value::EngineValue;
use crate::api::error_reporter::Metadata;
use crate::api::result_path::ResultPath;
use crate::runtime::errors::{FieldFetchingError, InternalEngineError, ResolverOutputMissingFieldError};
use crate::runtime::execution::context::{Place, StandardExecutionContext};
use crate::runtime::execution::demand::{Demand, PlannedField, PlannedResolver};
use crate::runtime::execution::object::{
    Cell, CellRef, FieldToStart, FieldValue, FromField, Object, Resolved, ValueBuilder,
};
use crate::runtime::execution::operation::Operation;
use crate::runtime::execution::read::UnreadableError;
use crate::runtime::execution::reference::{as_node, as_object_data};
use crate::runtime::execution::requirement::RequiringPlace;
use crate::runtime::execution::subscription::SubscriptionStep;
use crate::runtime::execution::{complete, introspection, told};
use crate::runtime::resolvers::error_handler::report;
use crate::runtime::value::Outcome;

/// Whether something has to run for the field. If its arguments are wrong, nothing does.
pub fn is_active(object: &Object, field: &PlannedField) -> bool {
    field.failure.is_none()
        && !field.key.name.starts_with("__")
        && (field.resolver.is_some() || object.operation().request.is_subscription_type(&object.object_type().name))
}

/// Reads passive fields.
///
/// It waits for the object once, and not for each field, unless the object has fields that are not there yet.
pub async fn read_all(object: Object, fields: Vec<FieldToStart>) {
    let object = &object;
    let mut others = fields;
    let is_known = |it: &mut FieldToStart| is_known_before_loading(object, &it.field);
    for FieldToStart { field, cell } in others.extract_if(.., is_known).collect::<Vec<_>>() {
        cell.set(read(object, &field).await);
    }
    if others.is_empty() {
        return;
    }
    let is_waiting = matches!(object.source().await, Ok(source) if as_object_data(source).is_some_and(|data| data.as_sync().is_none()));
    if is_waiting {
        join_all(others.iter().map(|it| async { it.cell.set(read(object, &it.field).await) })).await;
        return;
    }
    for FieldToStart { field, cell } in others {
        cell.set(read(object, &field).await);
    }
}
/// Whether the value of a passive field does not come from what the object is loaded from.
fn is_known_before_loading(object: &Object, field: &PlannedField) -> bool {
    let name = &field.key.name;
    field.failure.is_some()
        || is_parent_field(&field.definition)
        || name.starts_with("__")
        || (name == "id" && as_node(object.given_source()).is_some())
}

async fn read(object: &Object, field: &Arc<PlannedField>) -> Outcome<FieldValue> {
    if let Some(failure) = &field.failure {
        return Err(failure.clone());
    }
    if is_parent_field(&field.definition) {
        return parent_of(object, field);
    }
    let value = match read_value(object, field).await {
        Ok(value) => value,
        Err(failure) => match failure.downcast_ref::<UnreadableError>() {
            // The resolver returned an object that it had read itself, where the field was missing already.
            Some(UnreadableError { reason }) if reason.is::<ResolverOutputMissingFieldError>() => {
                return Ok(FieldValue { missing: Some(reason.clone()), ..Resolved::Null.into() });
            }
            _ => return Err(fetching_failure(object, field, failure)),
        },
    };
    match value {
        Some(value) => build(object, field, object.operation(), value),
        None => Ok(FieldValue { missing: Some(missing_field(object, field)), ..Resolved::Null.into() }),
    }
}

/// The value of a passive field, or `None` if the object does not have it.
async fn read_value(object: &Object, field: &PlannedField) -> Outcome<Option<EngineValue>> {
    let (type_name, name) = (&object.object_type().name, &field.key.name);
    if name.starts_with("__") || type_name.starts_with("__") {
        return introspection::fetch(object, field).map(Some);
    }
    if let Some(node) = as_node(object.given_source()).filter(|_| name == "id") {
        // It is known before the node is loaded, and the object of the resolver does not need to have it.
        return Ok(Some(EngineValue::Scalar(node.id.as_str().into())));
    }
    let source = object.source().await.clone()?;
    if source.is_null() {
        return Ok(Some(EngineValue::Null));
    }
    if let EngineValue::Scalar(JsonValue::Object(properties)) = &source {
        return Ok(properties.get(name.as_str()).cloned().map(EngineValue::from));
    }
    let Some(data) = as_object_data(&source) else { return Ok(None) };
    let (arguments, key) = (&*field.key.arguments, field.selected.field.response_name());
    let value = match data.as_sync() {
        Some(data) => data.get_field(name, arguments, key)?,
        None => data.fetch_field(name, arguments, key).await?,
    };
    let id = object.node_id().filter(|_| value.is_none() && name == "id");
    Ok(value.or(id.map(|id| EngineValue::Scalar(id.into()))))
}

/// A `@parent` field is the object that contains the current one. It is null at the root, and if that object has another
/// type than the field.
fn parent_of(object: &Object, field: &PlannedField) -> Outcome<FieldValue> {
    let Some(from) = object.from() else { return Ok(Resolved::Null.into()) };
    let parent = from.object.upgrade()?;
    let (expected, found) = (field.definition.ty.inner_named_type(), &parent.object_type().name);
    let schema = object.operation().request.active_schema.schema();
    if expected != found && !schema.is_subtype(expected, found) {
        return Ok(Resolved::Null.into());
    }
    // From here on, the two objects refer to each other.
    object.operation().request.keep(object);
    Ok(Resolved::Object(parent).into())
}

/// The failure of a field that its object does not have. Reports it if a resolver is responsible for the object.
fn missing_field(object: &Object, field: &PlannedField) -> Error {
    let request = &object.operation().request;
    let (object_type, field_name) = (object.object_type().name.to_string(), field.key.name.to_string());
    let failure = ResolverOutputMissingFieldError { object_type: object_type.clone(), field_name: field_name.clone() };
    let failure = Error::from(failure);
    if object.is_from_resolver() {
        let metadata = Metadata {
            field_name: Some(field_name),
            parent_type: Some(object_type),
            is_framework_error: Some(false),
            request_context: request.request_context.clone(),
            ..Metadata::default()
        };
        report(&*request.missing_field_reporter, &failure, &failure.to_string(), &metadata);
    }
    failure
}

/// Starts an active field.
pub fn start(object: &Object, field: Arc<PlannedField>, cell: CellRef) {
    let object = object.clone();
    object.operation().scope.clone().begin(async move {
        let operation = object.operation();
        let value = resolve(&object, &field, operation).await;
        cell.set(value.and_then(|value| build(&object, &field, operation, value)));
    });
}

/// Runs the resolver of a field. `operation` has the object of the query type that it reads.
async fn resolve(object: &Object, field: &Arc<PlannedField>, operation: &Arc<Operation>) -> Outcome<EngineValue> {
    let request = &operation.request;
    let result = match (&request.subscription, &field.resolver) {
        (Some(step), resolver) if request.is_subscription_type(&object.object_type().name) => {
            match (&**step, resolver) {
                (SubscriptionStep::Event { event, .. }, _) => event.clone(),
                (SubscriptionStep::Start(_), Some(resolver)) => {
                    let resolved = call_resolver(object, field, resolver, operation).await;
                    resolved.and_then(|resolved| step.keep_events(&resolved))
                }
                (SubscriptionStep::Start(_), None) => {
                    let (type_name, name) = (&object.object_type().name, &field.key.name);
                    Err(Error::message(format!("{type_name}.{name} has no resolver that gives its events")))
                }
            }
        }
        (_, Some(resolver)) => call_resolver(object, field, resolver, operation).await,
        (_, None) => Ok(EngineValue::Null),
    };
    result.map_err(|failure| fetching_failure(object, field, failure))
}

/// Calls the resolver of a field with what it requires.
///
/// The variables of the required selections are resolved before the call, so a failure there fails the field. The
/// selections themselves are only waited for if the resolver reads them.
async fn call_resolver(
    object: &Object,
    field: &Arc<PlannedField>,
    resolver: &PlannedResolver,
    operation: &Arc<Operation>,
) -> Outcome<EngineValue> {
    let mut place = place_of_field(object, field, operation);
    place.context.current_resolver = Some(resolver.caller.clone());
    let place = Arc::new(place);
    for required in [&resolver.object, &resolver.query].into_iter().flatten() {
        required.ready(&place).await?;
    }
    let request = &operation.request;
    let selections = field.told(request, told::is_selective(request, field)?)?;
    resolver.dispatcher.resolve(&place, resolver, selections).await
}

/// Gives the value of a field the shape of its type.
fn build(
    object: &Object,
    field: &Arc<PlannedField>,
    operation: &Arc<Operation>,
    value: EngineValue,
) -> Outcome<FieldValue> {
    let builder = ValueBuilder { object, field, operation };
    builder.build(&field.definition.ty, value, &|| path_of(object, field)).map_err(|failure| {
        InternalEngineError::wrap_unless_located(failure, &path_of(object, field), location_of(field))
    })
}

fn fetching_failure(object: &Object, field: &PlannedField, failure: Error) -> Error {
    FieldFetchingError::wrap(failure, path_of(object, field), location_of(field))
}

/// Runs the fields of a mutation or a subscription, or of an object that only groups mutations: each one starts when the
/// one before it is done, with everything below it that is not deferred.
///
/// If one makes the object null, the fields after it do not run. What a resolver or a check requires of the object does
/// not wait for its turn, because they wait for it.
pub fn start_serially(object: &Object, demand: &Arc<Demand>, fields: Vec<FieldToStart>) -> Outcome<()> {
    let request = &object.operation().request;
    let scope = &object.operation().scope;
    let response = demand.response(request, object.object_type())?;
    let mut in_order = Vec::new();
    for FieldToStart { field, cell } in fields {
        let of_response = response.fields.values().find(|it| it.key == field.key).cloned();
        match of_response {
            Some(of_response) => in_order.push((field, cell, of_response)),
            None => {
                let object = object.clone();
                scope.begin(async move { run_alone(&object, &field, &cell).await });
            }
        }
    }
    let object = object.clone();
    scope.begin(async move {
        let mut is_null = false;
        for (field, cell, of_response) in in_order {
            if is_null {
                cell.set(Ok(Resolved::Skipped.into()));
                continue;
            }
            run_alone(&object, &field, &cell).await;
            is_null = complete::makes_object_null(&object, &of_response).await;
        }
    });
    Ok(())
}

/// Runs a field of a mutation or a subscription, if its access check allows that. Otherwise it is null.
///
/// It has an object of the query type of its own, and so has everything below it, because it can change what is in there.
async fn run_alone(object: &Object, field: &Arc<PlannedField>, cell: &Cell) {
    if !is_active(object, field) {
        object.start_field_check(field, cell, object.operation());
        return cell.set(read(object, field).await);
    }
    let request = &object.operation().request;
    let run = async {
        let before = object.operation().with_new_query()?;
        object.start_field_check(field, cell, &before);
        if !matches!(cell.check().await, Ok(None | Some(CheckerResult::Success))) {
            if let Some(step) = &request.subscription {
                step.refuse();
            }
            return Ok(Resolved::Null.into());
        }
        let value = resolve(object, field, &before).await;
        request.forget_loaded();
        build(object, field, &before.with_new_query()?, value?)
    };
    cell.set(run.await);
}

/// The path of a field, where it was asked for first.
fn path_of(object: &Object, field: &PlannedField) -> ResultPath {
    object.path().segment(field.selected.field.response_name().as_str())
}
/// Where the field is in the document that selects it.
fn location_of(field: &PlannedField) -> Option<SourceLocation> {
    field.selected.origin.fragments.source_location(field.selected.field.location())
}

/// The resolver that is responsible for an object, or that asked for a field of it.
pub fn caller_at(object: &Object, field: &PlannedField) -> Option<Arc<Caller>> {
    let operation = object.operation().caller.as_ref();
    operation.or(object.caller()).or(field.selected.origin.caller.as_ref()).cloned()
}

/// Where the resolver or the check of a field runs. `operation` has the object of the query type that it reads.
pub fn place_of_field(object: &Object, field: &Arc<PlannedField>, operation: &Arc<Operation>) -> RequiringPlace {
    let mut context = StandardExecutionContext::at(Place {
        operation: operation.clone(),
        origin: field.selected.origin.clone(),
        caller: caller_at(object, field),
        is_serial: operation.request.is_serial(&object.object_type().name),
    });
    context.field_path = Some(path_of(object, field));
    RequiringPlace {
        object: object.clone(),
        arguments: field.key.arguments.clone(),
        context,
        variables: Arc::default(),
    }
}
/// Where the access check for the type of an object runs. `from` leads to the object.
pub fn place_of_object(object: &Object, from: &FromField) -> RequiringPlace {
    let mut context = StandardExecutionContext::at(place_in_execution(object, from));
    context.field_path = Some(object.path().clone());
    RequiringPlace { object: object.clone(), arguments: Arc::default(), context, variables: Arc::default() }
}
/// The place of the field that leads to an object, for work that is about the object.
pub fn place_in_execution(object: &Object, from: &FromField) -> Place {
    // It is gone if the request is over.
    let parent = from.object.upgrade().ok();
    Place {
        operation: object.operation().clone(),
        origin: from.field.selected.origin.clone(),
        caller: parent.as_ref().and_then(|parent| caller_at(parent, &from.field)),
        is_serial: parent.is_some_and(|parent| object.operation().request.is_serial(&parent.object_type().name)),
    }
}
