//! Fetches the fields of objects and stores the results. `field_completer` makes the response of them.
//!
//! `fetch_object` collects the selected fields of the current object and starts each of them. A field
//! is fetched at most once per object: the first request writes the raw value and the access check into
//! the field's cell in the `ObjectEngineResult`, and later requests read that cell. Before the data
//! fetcher runs, the child plans of the field (what its resolver and checker require) are launched in
//! the background. The fetched value is turned into an `EngineResult`, and for objects and lists of
//! objects the fields below are fetched in the same way.
//!
//! Nothing here waits unless it has to: results are `Value`s, which are either ready or pending. A pending value
//! makes progress while something waits for it. What fetches an object waits for everything below it, and so
//! keeps all of it going.
use std::collections::VecDeque;
use std::pin::pin;
use std::sync::{Arc, Mutex, OnceLock, PoisonError};

use apollo_compiler::ast::Type;
use apollo_compiler::schema::ExtendedType;
use apollo_compiler::Name;
use cortenql_errors::error::{Error, Kind};
use cortenql_graphql::extensions::is_parent_field;
use cortenql_graphql::parsed_selections::ParsedSelections;
use futures_util::future::{select, BoxFuture, Either, FutureExt};
use serde_json::Value as JsonValue;
use tokio::sync::SetOnce;

use crate::api::checker_result::CheckerResult;
use crate::api::engine_object_data::{EngineObjectData, GraphQLObjectType};
use crate::api::engine_value::EngineValue;
use crate::api::required_selection_set::RequiredSelectionSetId;
use crate::api::resolver_error::PathSegment;
use crate::runtime::errors::{FieldFetchingError, InternalEngineError};
use crate::runtime::execution::collect_fields::CollectedField;
use crate::runtime::execution::field_completer::makes_object_null;
use crate::runtime::execution::field_helpers::{
    collect_fields, engine_selection_set, find_required_plan, internal_error, needs_new_stack, result_key,
    result_or_failure_key, to_fetched_value, ResolvedVariables, VariableSource,
};
use crate::runtime::execution::field_resolution_result::{EngineResult, FetchedValue, FieldResolutionResult};
use crate::runtime::execution::loaded_together::{LoadedTogether, What};
use crate::runtime::execution::object_engine_result::{
    FieldCell, ObjectEngineResult, SlotValue, ACCESS_CHECK_SLOT, RAW_VALUE_SLOT,
};
use crate::runtime::execution::parameters::{ChildQueryPlanTarget, ExecutionParameters, ParentFieldValue};
use crate::runtime::execution::plain_fields::{required_in_memory, PlainObject, PlainValue};
#[cfg(test)]
use crate::runtime::execution::probe::Step;
use crate::runtime::execution::request_scope::RequestScope;
use crate::runtime::execution::together::{FieldValues, Selected};
use crate::runtime::incremental::defer::ExecutionPlan;
use crate::runtime::object_data::lazy::{as_object_data, LazyEngineObjectData};
use crate::runtime::query_plan::QueryPlan;
use crate::runtime::resolvers::access_check_runner::{combine_with_type_check, field_check, type_check, CheckValue};
use crate::runtime::resolvers::data_fetcher::{field_location, start_fetch, DataFetchingEnvironment};
use crate::runtime::select::create_selections;
use crate::runtime::value::{Outcome, Value};

/// Whether the fields of an object wait for each other. Mutations do.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExecutionMode {
    /// All fields of the object start together.
    Normal,
    /// Each field starts when the one before it is done, in the order of the selection.
    Serial,
}

/// The result of a field, ready or pending.
type FieldResult = Value<Arc<FieldResolutionResult>>;

/// Work that somebody waits for. It is done when the last clone is dropped, so what goes on in the background has one.
#[derive(Clone)]
struct Group(Arc<OpenGroup>);
struct OpenGroup {
    /// Set when the group is done, or when something in it failed.
    result: Arc<SetOnce<Outcome<()>>>,
    /// A group that this one is a part of.
    parent: Option<Group>,
}
impl Drop for OpenGroup {
    fn drop(&mut self) {
        let _ = self.result.set(Ok(()));
    }
}
impl Group {
    fn new(parent: Option<Group>) -> Self {
        Self(Arc::new(OpenGroup { result: Arc::default(), parent }))
    }
    fn fail(&self, failure: &Error) {
        let _ = self.0.result.set(Err(failure.clone()));
        if let Some(parent) = &self.0.parent {
            parent.fail(failure);
        }
    }
    /// Gives up this clone. The value is there when the group is done.
    fn finish(self) -> Value<()> {
        let result = self.0.result.clone();
        drop(self);
        match result.get() {
            Some(outcome) => Value::from_outcome(outcome.clone()),
            None => Value::pending(async move { result.wait().await.clone() }),
        }
    }
}

/// Who waits for what is being fetched.
#[derive(Clone)]
struct Waiters {
    /// Waits for everything.
    all: Group,
    /// Does not wait for what `@defer` leaves for later. The next mutation is such a one.
    non_deferred: Group,
    /// Whether nobody wants to know a failure, because it is reported when the value is completed.
    is_quiet: bool,
}
impl Waiters {
    fn fail(&self, failure: &Error) {
        if !self.is_quiet {
            self.all.fail(failure);
            self.non_deferred.fail(failure);
        }
    }
    /// Fails the waiters if fetching could not start.
    fn check(&self, outcome: Outcome<()>) {
        if let Err(failure) = outcome {
            self.fail(&failure);
        }
    }
}

/// Tells an object that its fields are fetched, when the last clone in an `Arc` is dropped.
struct FieldsFetched(ObjectEngineResult);
impl Drop for FieldsFetched {
    fn drop(&mut self) {
        self.0.set_fields_resolved();
    }
}

/// Fetches the selected fields of the current object, and everything below them.
///
/// The returned value is done when all of it is fetched, including deferred fields. Failures of single
/// fields are stored with the fields and do not fail it. `Err` means that fetching could not start.
pub fn fetch_object(parameters: &Arc<ExecutionParameters>, mode: ExecutionMode) -> Outcome<Value<()>> {
    let all = Group::new(None);
    let waiters = Waiters { non_deferred: all.clone(), all: all.clone(), is_quiet: false };
    dispatch_object(parameters, mode, &waiters)?;
    drop(waiters);
    Ok(all.finish())
}

/// Objects that only group mutations are executed like the mutation type itself.
fn mode_for(parameters: &ExecutionParameters, object_type: &GraphQLObjectType) -> ExecutionMode {
    match parameters.request.full_schema.is_mutation_namespace_type(&object_type.name) {
        true => ExecutionMode::Serial,
        false => ExecutionMode::Normal,
    }
}

/// Collects the fields of the current object and starts them, together or one after another.
///
/// Calls `set_fields_resolved` on the object when its own fields are fetched.
fn dispatch_object(parameters: &Arc<ExecutionParameters>, mode: ExecutionMode, waiters: &Waiters) -> Outcome<()> {
    #[cfg(test)]
    parameters.request.probe.step(Step::FetchObject, parameters)?;
    let object = &parameters.current_object_engine_result;
    let fetched = Arc::new(FieldsFetched(object.clone()));
    let object_type = object.object_type();
    let collected = collect_fields(object_type, parameters)?;
    if mode == ExecutionMode::Serial {
        // Validation does not allow a `@defer` here, so all fields belong to one result.
        let fields = collected.fields.values().cloned().collect();
        dispatch_serially(parameters.clone(), object_type.clone(), fields, fetched, waiters.clone());
        return Ok(());
    }
    if !collected.requires_execution_plan(&parameters.defer_usages) {
        return dispatch_together(parameters, object_type, collected.fields.values(), &fetched, waiters);
    }
    let plan = ExecutionPlan::new(&collected.fields, &parameters.defer_usages);
    let deferred = Waiters { non_deferred: waiters.all.clone(), ..waiters.clone() };
    for (name, field) in &collected.fields {
        let waiters = if plan.fields.contains_key(name) { waiters } else { &deferred };
        start_fields(parameters, object_type, [field], &fetched, waiters)?;
    }
    Ok(())
}

/// Starts all of the fields that have something to do. If the object is a node that is not loaded yet, the fields
/// that are only read from it wait for it together, and not each on its own.
fn dispatch_together<'a>(
    parameters: &Arc<ExecutionParameters>,
    object_type: &GraphQLObjectType,
    fields: impl Iterator<Item = &'a Arc<CollectedField>>,
    fetched: &Arc<FieldsFetched>,
    waiters: &Waiters,
) -> Outcome<()> {
    let resolution = parameters.current_object_engine_result.resolution();
    if !matches!(resolution, Value::Pending(_)) {
        let fields = without_plain_fields(parameters, fields);
        return start_fields(parameters, object_type, fields, fetched, waiters);
    }
    let (waiting, others): (Vec<_>, Vec<_>) = fields.partition(|field| is_only_read(parameters, object_type, field));
    if !waiting.is_empty() {
        let (parameters, object_type) = (parameters.clone(), object_type.clone());
        let (fetched, waiters) = (fetched.clone(), waiters.clone());
        let waiting: Vec<_> = waiting.into_iter().cloned().collect();
        // If the object fails, the fields find that out themselves.
        parameters.current_object_engine_result.clone().when_resolved(move || {
            let waiting = without_plain_fields(&parameters, waiting.iter());
            waiters.check(start_fields(&parameters, &object_type, waiting, &fetched, &waiters));
        });
    }
    start_fields(parameters, object_type, others, fetched, waiters)
}

/// The fields that have to be started. The others are in memory, and `field_completer` reads them from there.
fn without_plain_fields<'a>(
    parameters: &ExecutionParameters,
    fields: impl Iterator<Item = &'a Arc<CollectedField>>,
) -> Vec<&'a Arc<CollectedField>> {
    let object = PlainObject::new(parameters);
    fields.filter(|field| !object.as_ref().is_some_and(|object| object.is_in_memory(field))).collect()
}

/// Whether a field is just read from the object, so that nothing of it can start before the object is there. The
/// `id` of a node is known before that, and resolvers that only need the `id` should not wait.
fn is_only_read(parameters: &ExecutionParameters, object_type: &GraphQLObjectType, field: &CollectedField) -> bool {
    let (type_name, field_name) = (&object_type.name, field.field_name());
    let registry = &parameters.request.dispatcher_registry;
    let definition = parameters.schema().schema().type_field(type_name, field_name);
    field_name != "id"
        && !field_name.starts_with("__")
        && field.child_plans().is_empty()
        && registry.field_resolver(type_name, field_name).is_none()
        && registry.field_checker(type_name, field_name).is_none()
        && definition.is_ok_and(|definition| !is_parent_field(definition))
}

/// Starts these fields of the current object, in their order.
fn start_fields<'a>(
    parameters: &Arc<ExecutionParameters>,
    object_type: &GraphQLObjectType,
    fields: impl IntoIterator<Item = &'a Arc<CollectedField>>,
    fetched: &Arc<FieldsFetched>,
    waiters: &Waiters,
) -> Outcome<()> {
    for field in fields {
        let field_parameters = parameters.for_field(object_type, field)?;
        resolve_field(&field_parameters, field, true, Some(fetched), waiters)?;
    }
    Ok(())
}

/// Each field starts when the one before it is done, with everything below it that is not deferred.
/// If one fails or makes the object null, the fields after it are not executed. Each has a query result of its own,
/// because the field before it can have changed what is in there.
///
/// This is a loop in one task. A client decides how many fields there are, so they must not be nested in each other.
fn dispatch_serially(
    parameters: Arc<ExecutionParameters>,
    object_type: GraphQLObjectType,
    mut fields: VecDeque<Arc<CollectedField>>,
    fetched: Arc<FieldsFetched>,
    waiters: Waiters,
) {
    let scope = parameters.scope().clone();
    let of_fields = waiters.clone();
    let all = async move {
        while let Some(field) = fields.pop_front() {
            let field_parameters = parameters.with_new_query_result().for_field(&object_type, &field)?;
            // What is deferred goes on while the next field runs.
            let group = Group::new(Some(of_fields.non_deferred.clone()));
            let of_field = Waiters { non_deferred: group.clone(), ..of_fields.clone() };
            resolve_field(&field_parameters, &field, true, Some(&fetched), &of_field)?;
            drop(of_field);
            group.finish().wait().await?;
            if !fields.is_empty() && makes_object_null(&parameters, &field)?.wait().await? {
                skip_fields(&parameters, &object_type, &mut fields)?;
            }
        }
        Ok(())
    };
    scope.begin(async move { waiters.check(all.await) });
}
/// Leaves out the fields of the current object that are left, because the object is null without them. Completion may
/// wait for them already, so each gets a value.
fn skip_fields(
    parameters: &Arc<ExecutionParameters>,
    object_type: &GraphQLObjectType,
    fields: &mut VecDeque<Arc<CollectedField>>,
) -> Outcome<()> {
    for field in fields.drain(..) {
        let key = result_or_failure_key(&*parameters.for_field(object_type, &field)?, &field);
        let skipped = || Ok([Value::Ready(SlotValue::Skipped), Value::Ready(SlotValue::Null)]);
        parameters.current_object_engine_result.compute_if_absent(&key, skipped)?;
    }
    Ok(())
}

/// Fetches a field, unless that was done before. The parameters are those of the field.
///
/// With `resolve_nested` the objects below the field are fetched too. `fetched` is told when the value of the field is
/// there, and `waiters` when everything below it is.
///
/// If the arguments of the field are invalid, such as a null variable for a non-null one, the failure is its result.
/// That only concerns this field, and `field_completer` reports it.
fn resolve_field(
    parameters: &Arc<ExecutionParameters>,
    field: &Arc<CollectedField>,
    resolve_nested: bool,
    fetched: Option<&Arc<FieldsFetched>>,
    waiters: &Waiters,
) -> Outcome<()> {
    if let Err(failure) = parameters.step_info.arguments() {
        return store_failure(parameters, field, failure);
    }
    let environment = DataFetchingEnvironment::new(parameters)?;
    let key = result_key(parameters, field)?;
    let is_parent = is_parent_field(parameters.step_info.field_definition()?);
    #[cfg(test)]
    if !is_parent {
        parameters.request.probe.step(Step::ExecuteField, parameters)?;
    }

    // What is below a mutation must not see anything that was read before the mutation ran.
    let after = match is_mutation_or_subscription_field(parameters)? {
        true => parameters.with_new_query_result(),
        false => parameters.clone(),
    };

    let is_for_check = parameters.plan.query_plan.is_for_checker;
    let cell = parameters.current_object_engine_result.cell_optimistically(&key);
    let mut fetch = None;
    // Only the first one that wants the field gets to do this.
    let is_new = cell.claim(|| {
        launch_field_child_plans(parameters, field, &environment, |plan| !(is_for_check && plan.is_for_checker))?;
        if is_parent {
            fetch_parent_field(parameters, field, &environment, &cell)?;
        } else {
            fetch = fetch_field(parameters, &after, field, &environment, &cell);
        }
        Ok(())
    })?;
    // Otherwise the checks run already, if there are any.
    let start_checks = !is_new && !is_for_check;
    if start_checks {
        parameters.scope().drive(cell.get_value(ACCESS_CHECK_SLOT));
    }

    let below =
        Below { parameters: after, field: field.clone(), resolve_nested, start_checks, waiters: waiters.clone() };
    let fetched = fetched.cloned();
    match fetch {
        Some(fetch) => {
            below.fetch_after_data_fetcher(fetch, cell, fetched);
            Ok(())
        }
        None => below.fetch_after_value(cell.get_value(RAW_VALUE_SLOT), fetched),
    }
}

/// Gives the field a failure as its result, unless it has one already.
fn store_failure(parameters: &Arc<ExecutionParameters>, field: &Arc<CollectedField>, failure: Error) -> Outcome<()> {
    parameters.request.note_failure();
    let key = result_or_failure_key(parameters, field);
    let failed = || Ok([Value::Failed(failure), Value::Ready(SlotValue::Null)]);
    parameters.current_object_engine_result.compute_if_absent(&key, failed)?;
    Ok(())
}

/// Gives the field a failure if the task that fetches it is dropped. Otherwise those who read it would wait forever.
struct FailIfCancelled {
    cell: FieldCell,
    scope: RequestScope,
}
impl Drop for FailIfCancelled {
    fn drop(&mut self) {
        if matches!(self.cell.get_value(RAW_VALUE_SLOT), Value::Pending(_)) {
            self.cell.set(RAW_VALUE_SLOT, Value::Failed(self.scope.cancellation()));
        }
    }
}

/// What there is to do for a field once its value is there.
struct Below {
    /// The parameters for what is below the field.
    parameters: Arc<ExecutionParameters>,
    field: Arc<CollectedField>,
    resolve_nested: bool,
    start_checks: bool,
    waiters: Waiters,
}
impl Below {
    /// Waits for the data fetcher in the background, puts the result into the cell and goes on below it.
    fn fetch_after_data_fetcher(self, fetch: Fetch, cell: FieldCell, fetched: Option<Arc<FieldsFetched>>) {
        let scope = self.parameters.scope().clone();
        let cancelled = FailIfCancelled { cell, scope: scope.clone() };
        scope.spawn_task(async move {
            let result = fetched_result(&self.parameters, &self.field, fetch.await);
            cancelled.cell.set(RAW_VALUE_SLOT, result.clone());
            drop(fetched);
            self.waiters.check(self.fetch(result));
        });
    }
    /// Goes on below a value that somebody else may still be fetching. If it is there already, this happens at once.
    fn fetch_after_value(self, raw: Value<SlotValue>, fetched: Option<Arc<FieldsFetched>>) -> Outcome<()> {
        if !matches!(raw, Value::Pending(_)) {
            return self.fetch(raw);
        }
        let scope = self.parameters.scope().clone();
        scope.begin(async move {
            let raw = Value::from_outcome(raw.wait().await);
            drop(fetched);
            self.waiters.check(self.fetch(raw));
        });
        Ok(())
    }
    /// Fetches the objects below the field.
    fn fetch(&self, raw: Value<SlotValue>) -> Outcome<()> {
        if !self.resolve_nested {
            return Ok(());
        }
        // The failure of the field is in its cell, and there is nothing below it.
        let Ok(result) = raw.into_completed().and_then(raw_result) else { return Ok(()) };
        let ty = &self.parameters.step_info.ty;
        fetch_nested_object(&result, ty, &self.field, &self.parameters, self.start_checks, &self.waiters)
    }
}

/// The result of a field for what its data fetcher gave.
fn fetched_result(
    parameters: &Arc<ExecutionParameters>,
    field: &Arc<CollectedField>,
    fetched: Outcome<EngineValue>,
) -> Value<SlotValue> {
    if field.field_name() != "__typename" && is_mutation_or_subscription_field(parameters).unwrap_or(false) {
        parameters.request.forget_loaded();
    }
    let field_type = parameters.step_info.unwrapped_non_null_type();
    let result = to_fetched(parameters, field, fetched).and_then(|fetched| {
        let builder = ResultBuilder::new(parameters);
        builder.build(&field_type, fetched, false)?.into_completed()
    });
    slot(parameters, field, result)
}

/// The slot for a result. A failure that has no path and location yet gets those of the field.
fn slot(
    parameters: &Arc<ExecutionParameters>,
    field: &Arc<CollectedField>,
    result: Outcome<Arc<FieldResolutionResult>>,
) -> Value<SlotValue> {
    match result {
        Ok(result) => Value::Ready(SlotValue::Raw(result)),
        Err(failure) if failure.kind() == Kind::Cancelled => Value::Failed(failure),
        Err(failure) => {
            parameters.request.note_failure();
            let location = field_location(parameters, field);
            Value::Failed(InternalEngineError::wrap_unless_located(failure, parameters.path(), location))
        }
    }
}

/// Fetches a field that was left out because it is in memory, if its value is not what the schema promises. Then
/// it has a result like any other field, and `field_completer` can report what is wrong.
pub(crate) fn fetch_plain_field(parameters: &Arc<ExecutionParameters>, field: &Arc<CollectedField>) -> Outcome<()> {
    let object_type = parameters.current_object_engine_result.object_type();
    in_background(|waiters| resolve_field(&parameters.for_field(object_type, field)?, field, true, None, waiters))
}

/// Starts something that nobody waits for.
fn in_background(start: impl FnOnce(&Waiters) -> Outcome<()>) -> Outcome<()> {
    let all = Group::new(None);
    start(&Waiters { non_deferred: all.clone(), all, is_quiet: true })
}

/// The field result in a raw value slot. A null slot gives an empty result; a checker result or a field that was
/// skipped is an error.
pub(crate) fn raw_result(slot: SlotValue) -> Outcome<Arc<FieldResolutionResult>> {
    match slot {
        SlotValue::Raw(result) => Ok(result),
        SlotValue::Null => Ok(Arc::default()),
        SlotValue::Skipped => Err(Error::message("The field was not executed, because a field before it failed")),
        SlotValue::Checker(_) => Err(internal_error("Expected raw slot to contain a FieldResolutionResult")),
    }
}

/// Resolves a field for a resolver that refers to it, but nothing below it.
///
/// Waits for the field and reads it as a resolver does: errors of the field and of its access check
/// are an `Err`, where the directives on the selection decide whether a check error counts.
pub async fn resolve_shallow_field_result(
    parameters: &Arc<ExecutionParameters>,
    field: &Arc<CollectedField>,
) -> Outcome<Arc<FieldResolutionResult>> {
    in_background(|waiters| resolve_field(parameters, field, false, None, waiters))?;
    let object = &parameters.current_object_engine_result;
    let type_name = object.object_type().name.as_str();
    let selections = ParsedSelections {
        type_name: type_name.to_owned(),
        selections: parameters.selection_set.to_ast(parameters.schema().schema()),
        fragments: (*parameters.plan.query_plan.fragments.source).clone(),
    };
    let variables = (*parameters.plan.coerced_variables).clone();
    let selections = create_selections(&parameters.request.full_schema, selections, variables)?;
    let directives = selections.field_directives_of_selection(type_name, field.response_key())?;
    object.fetch_for_resolver(&result_key(parameters, field)?, directives).await
}

/// Starts to fetch what the resolver and the checker of a field require.
///
/// Each required selection set is launched once. The object selections of the resolver go to the
/// current object and its query selections to the query result; other plans go where their parent type
/// says. `collect_fields` has already left out the plans of other types and fields. `is_wanted` can leave out more.
fn launch_field_child_plans(
    parameters: &Arc<ExecutionParameters>,
    field: &CollectedField,
    environment: &DataFetchingEnvironment,
    is_wanted: impl Fn(&QueryPlan) -> bool,
) -> Outcome<()> {
    if field.child_plans().is_empty() {
        return Ok(());
    }
    let object_type = &parameters.current_object_engine_result.object_type().name;
    let field_name = field.field_name();
    let resolver = parameters.request.dispatcher_registry.field_resolver(object_type, field_name);
    let object_selections = resolver.and_then(|resolver| resolver.object_selection_set()).map(|set| set.id());
    let query_selections = resolver.and_then(|resolver| resolver.query_selection_set()).map(|set| set.id());
    let mut seen: Vec<RequiredSelectionSetId> = Vec::new();
    for child in field.child_plans() {
        let id = child.required_selection_set_id;
        if seen.contains(&id) {
            continue;
        }
        let plan = find_required_plan(id, parameters)?;
        if !is_wanted(&plan) {
            continue;
        }
        let is_for_object = Some(id) == object_selections;
        let known_object = if is_for_object { required_in_memory(parameters, &plan)? } else { None };
        if let Some(object) = known_object {
            // The resolver reads what it requires from there, so nothing has to be fetched.
            environment.set_known_object(object);
            seen.push(id);
            continue;
        }

        let target = if is_for_object {
            ChildQueryPlanTarget::CurrentObjectResult
        } else if Some(id) == query_selections {
            ChildQueryPlanTarget::CurrentQueryResult
        } else {
            parameters.target_for_child_plan(&plan)
        };
        launch_query_plan(parameters, &plan, target, environment.resolved_variables(), &seen)?;
        seen.push(id);
    }
    Ok(())
}

/// Executes a plan in the background, after the plans that it depends on.
///
/// The plans in `seen` are already launched, so they are left out. The variables of the plan are resolved in the
/// background before its fields are fetched. A failure of the plan is only logged.
pub fn launch_query_plan(
    parameters: &Arc<ExecutionParameters>,
    plan: &Arc<QueryPlan>,
    target: ChildQueryPlanTarget,
    resolved: &Arc<ResolvedVariables>,
    seen: &[RequiredSelectionSetId],
) -> Outcome<()> {
    let mut seen_here: Vec<_> = seen.iter().copied().chain(plan.required_selection_set_id).collect();
    for &child_id in &plan.child_plan_ids {
        if seen_here.contains(&child_id) {
            continue;
        }
        let child = find_required_plan(child_id, parameters)?;
        let child_target = match &target {
            ChildQueryPlanTarget::ResolvedFieldObjectResult { .. }
            | ChildQueryPlanTarget::IsolatedRootResults { .. } => target.clone(),
            _ => parameters.target_for_child_plan(&child),
        };
        launch_query_plan(parameters, &child, child_target, resolved, seen)?;
        seen_here.push(child_id);
    }

    let scope = parameters.scope();
    scope.launch(run_query_plan(parameters.clone(), plan.clone(), target, resolved.clone()));
    Ok(())
}

/// Resolves the variables of a plan and then fetches its fields, with everything below them.
async fn run_query_plan(
    parameters: Arc<ExecutionParameters>,
    plan: Arc<QueryPlan>,
    target: ChildQueryPlanTarget,
    resolved: Arc<ResolvedVariables>,
) -> Outcome<()> {
    let arguments = match &target {
        // The check of a type does not know the field that gave the object.
        ChildQueryPlanTarget::ResolvedFieldObjectResult { .. } => Arc::default(),
        _ => parameters.step_info.arguments()?,
    };
    let results = parameters.child_plan_variable_results(&plan, &target);
    let context = parameters.engine_execution_context();
    let source =
        VariableSource { context, arguments, current_result: results.current, query_result: results.query, resolved };
    let variables = source.resolve(&plan).await?;
    let child = parameters.for_child_plan(&plan, variables, target)?;
    let mode = mode_for(&child, child.current_object_engine_result.object_type());
    fetch_object(&child, mode)?.wait().await
}

/// Gives the cell the access check, and the result if it is there at once. Otherwise returns the future for the value.
/// A failure of the engine is in both.
fn fetch_field(
    parameters: &Arc<ExecutionParameters>,
    after: &Arc<ExecutionParameters>,
    field: &Arc<CollectedField>,
    environment: &Arc<DataFetchingEnvironment>,
    cell: &FieldCell,
) -> Option<Fetch> {
    try_fetch_field(parameters, after, field, environment, cell).unwrap_or_else(|failure| {
        let location = field_location(parameters, field);
        let failure = InternalEngineError::wrap(failure, parameters.path().clone(), location);
        cell.set(RAW_VALUE_SLOT, Value::Failed(failure.clone()));
        cell.set(ACCESS_CHECK_SLOT, Value::Failed(failure));
        None
    })
}

/// Starts the access check of a field.
///
/// If the field is read for another check, that one does not look at the result. So this check, and what it requires,
/// only start if somebody else asks for the field. Otherwise a check that reads its own type would never end.
fn start_field_check(
    parameters: &Arc<ExecutionParameters>,
    field: &Arc<CollectedField>,
    environment: &Arc<DataFetchingEnvironment>,
) -> Outcome<CheckValue> {
    let is_checked = {
        let object_type = &parameters.step_info.object_type()?.name;
        parameters.request.dispatcher_registry.field_checker(object_type, field.field_name()).is_some()
    };
    if !is_checked || !parameters.plan.query_plan.is_for_checker {
        return field_check(parameters, environment);
    }
    let (parameters, field, environment) = (parameters.clone(), field.clone(), environment.clone());
    Ok(Value::pending(async move {
        launch_field_child_plans(&parameters, &field, &environment, |plan| plan.is_for_checker)?;
        field_check(&parameters, &environment)?.wait().await
    }))
}

/// A data fetcher that has to wait.
type Fetch = BoxFuture<'static, Outcome<EngineValue>>;

/// Starts the access check and the data fetcher of a field.
///
/// The check in the cell combines the check of the field with that of the type it resolved to. Fields of
/// mutations and subscriptions only run their data fetcher after the field check passed. `after` are the parameters
/// for what happens once the data fetcher is done.
fn try_fetch_field(
    parameters: &Arc<ExecutionParameters>,
    after: &Arc<ExecutionParameters>,
    field: &Arc<CollectedField>,
    environment: &Arc<DataFetchingEnvironment>,
    cell: &FieldCell,
) -> Outcome<Option<Fetch>> {
    let field_check = start_field_check(parameters, field, environment)?;
    // A mutation must not run without access. Other fields are fetched while the check runs.
    let is_gated = is_mutation_or_subscription_field(parameters)?;
    let gate = is_gated.then(|| field_check.clone());
    let fetched = fetch_value(parameters, environment, gate)?;
    let field_type = parameters.step_info.unwrapped_non_null_type();
    // An asynchronous data fetcher may be done already, so this polls it once.
    let started = match fetched {
        Value::Pending(future) => parameters.scope().poll_now(future.boxed()),
        fetched => Ok(fetched.into_completed()),
    };
    let still_fetching = match started {
        Ok(outcome) => {
            cell.set(RAW_VALUE_SLOT, fetched_result(after, field, outcome));
            None
        }
        Err(fetch) => Some(fetch),
    };
    let result = || cell.get_value(RAW_VALUE_SLOT).map(raw_result);
    cell.set(ACCESS_CHECK_SLOT, combine_with_type_check(after, environment, field_check, &field_type, result)?);
    Ok(still_fetching)
}

/// Whether the current field belongs to the mutation or subscription type, or to an object that only
/// groups mutations. The parameters must be those of a field.
pub(crate) fn is_mutation_or_subscription_field(parameters: &ExecutionParameters) -> Outcome<bool> {
    let object_type = parameters.step_info.object_type()?;
    let roots = &parameters.schema().schema().schema_definition;
    let is_root = [&roots.mutation, &roots.subscription]
        .into_iter()
        .any(|root| root.as_ref().is_some_and(|root| root.name == object_type.name));
    Ok(is_root || mode_for(parameters, object_type) == ExecutionMode::Serial)
}

/// Fetches the value of the field. With a gate, only if that check succeeds, and otherwise gives null.
fn fetch_value(
    parameters: &Arc<ExecutionParameters>,
    environment: &Arc<DataFetchingEnvironment>,
    gate: Option<CheckValue>,
) -> Outcome<Value<EngineValue>> {
    #[cfg(test)]
    parameters.request.probe.step(Step::FetchField, parameters)?;
    let environment = environment.clone();
    let fetch = move || {
        #[cfg(test)]
        if let Some(fetcher) = environment.parameters.request.probe.fetcher(&environment) {
            return fetcher(&environment).unwrap_or_else(Value::Failed);
        }
        start_fetch(&environment).unwrap_or_else(Value::Failed)
    };
    let subscription = parameters.request.subscription.clone();
    match gate {
        None => Ok(fetch()),
        Some(check) => check.then(move |check| match check_failure(check) {
            Some(_) => {
                if let Some(step) = subscription {
                    step.refuse();
                }
                Ok(Value::Ready(EngineValue::Null))
            }
            None => Ok(fetch()),
        }),
    }
}

/// Unwraps a fetched value, or wraps the failure of the data fetcher with the path and location of the field.
fn to_fetched(
    parameters: &Arc<ExecutionParameters>,
    field: &Arc<CollectedField>,
    fetched: Outcome<EngineValue>,
) -> Outcome<FetchedValue> {
    fetched.map(to_fetched_value).map_err(|failure| {
        let location = field_location(parameters, field);
        FieldFetchingError::wrap(failure, parameters.path().clone(), location)
    })
}

/// Why an access check does not allow access, if so.
pub(crate) fn check_failure(check: Outcome<SlotValue>) -> Option<Error> {
    match check {
        // Nothing guards the field.
        Ok(SlotValue::Null) | Ok(SlotValue::Checker(CheckerResult::Success)) => None,
        Ok(SlotValue::Checker(CheckerResult::Error(error))) => Some(error.error()),
        // Whatever else is there, nobody allowed access.
        Ok(SlotValue::Raw(_) | SlotValue::Skipped) => Some(internal_error("Expected the result of an access check")),
        Err(failure) => Some(failure),
    }
}

/// A `@parent` field is the object that contains the current one.
///
/// No data fetcher runs: the value refers to the parameters of that object. It is null at the root, and if that object
/// has another type than the field.
/// The access check of the field still runs.
fn fetch_parent_field(
    parameters: &Arc<ExecutionParameters>,
    field: &Arc<CollectedField>,
    environment: &Arc<DataFetchingEnvironment>,
    cell: &FieldCell,
) -> Outcome<()> {
    let check = start_field_check(parameters, field, environment)?;
    let field_type = parameters.step_info.unwrapped_non_null_type();
    let schema = parameters.schema().schema();
    let is_parent = |ancestor: &Arc<ExecutionParameters>| {
        let (expected, found) =
            (field_type.inner_named_type(), &ancestor.current_object_engine_result.object_type().name);
        expected == found || schema.is_subtype(expected, found)
    };
    let value = match parameters.nearest_object_ancestor()?.filter(is_parent) {
        None => EngineValue::Null,
        Some(ancestor) => EngineValue::Opaque(Arc::new(ParentFieldValue { parameters: ancestor })),
    };
    let builder = ResultBuilder::new(parameters);
    let result = builder.build(&field_type, to_fetched_value(value), false).and_then(Value::into_completed);
    cell.set(RAW_VALUE_SLOT, slot(parameters, field, result));
    cell.set(ACCESS_CHECK_SLOT, check);
    Ok(())
}

/// The JSON of a whole list that is answered in one step.
pub struct Answer {
    /// Whose selections it is for.
    field: Arc<CollectedField>,
    /// `None` if the list has to take the usual way, or if somebody took the answer.
    json: SetOnce<Mutex<Option<JsonValue>>>,
}
impl Answer {
    /// Ready when it is known whether there is an answer.
    pub fn is_known(self: &Arc<Self>) -> Value<()> {
        if self.json.initialized() {
            return Value::Ready(());
        }
        let answer = self.clone();
        Value::pending(async move {
            answer.json.wait().await;
            Ok(())
        })
    }
    /// Takes the JSON, because a copy of it would be large. Everybody after the first one gets `None`.
    pub fn take(&self) -> Option<JsonValue> {
        self.json.get()?.lock().unwrap_or_else(PoisonError::into_inner).take()
    }
}

/// A list from a resolver whose items get no cells for now, because the response is usually written without them.
///
/// Others can still ask for the cells: a resolver that requires the field, or another place of the query that selects
/// something in it that has to be fetched.
pub struct PlainList {
    /// Makes the cells.
    builder: ResultBuilder,
    /// The type of the items.
    item_type: Type,
    /// The items as the resolver returned them.
    items: Arc<[EngineValue]>,
    /// The cells, once somebody asked for them.
    cells: OnceLock<Outcome<Arc<[FieldCell]>>>,
    /// What is loaded for all items at once.
    loaded: Arc<LoadedTogether>,
    /// See `answer_together`.
    answer: OnceLock<Arc<Answer>>,
}
impl PlainList {
    /// One cell per item. Everybody gets the same ones.
    pub fn cells(&self) -> Outcome<Arc<[FieldCell]>> {
        self.cells.get_or_init(|| self.builder.cells(&self.item_type, &self.items)).clone()
    }
    /// The answer for this field, if the list was answered in one step for it.
    pub fn answer_of(&self, field: &Arc<CollectedField>) -> Option<Arc<Answer>> {
        self.answer.get().filter(|answer| Arc::ptr_eq(&answer.field, field)).cloned()
    }
    /// The number of items.
    pub fn len(&self) -> usize {
        self.items.len()
    }
}

/// Makes an engine result of a fetched value.
#[derive(Clone)]
struct ResultBuilder {
    /// The parameters of the field that was fetched. For a list in a list, those of the item that it is.
    parameters: Arc<ExecutionParameters>,
    /// What was loaded for the list that this makes the items of.
    loaded: Option<Arc<LoadedTogether>>,
}
impl ResultBuilder {
    /// Makes the result of the field of these parameters.
    fn new(parameters: &Arc<ExecutionParameters>) -> Self {
        Self { parameters: parameters.clone(), loaded: None }
    }
    /// What was loaded for the list that the value is in or below.
    fn loaded(&self) -> Option<Arc<LoadedTogether>> {
        self.loaded.as_ref().or_else(|| self.parameters.current_object_engine_result.loaded()).cloned()
    }

    /// Builds the result for a value of type `ty`. `is_item` tells whether the value is in a list.
    fn build(&self, ty: &Type, mut fetched: FetchedValue, is_item: bool) -> Outcome<FieldResult> {
        // From here on, everybody reads the reference that this request uses, and nobody has to look for it again.
        if let Some(lazy) = as_object_data(&fetched.value).as_ref().and_then(LazyEngineObjectData::of) {
            let used = lazy.clone().in_request(&self.parameters.request);
            if used.address() != lazy.address() {
                fetched.value = EngineValue::Object(used.data());
            }
        }
        let engine_result = self.engine_result(ty, &fetched, is_item)?;
        Ok(Value::Ready(Arc::new(FieldResolutionResult::from_fetched_value(engine_result, fetched))))
    }

    /// Chooses the kind of result by the type and the value: null, a leaf, a list of cells or an object.
    ///
    /// Fails if a list type has a value that is not a list, if the value of an abstract type is not an
    /// object, or if that object's type is not a possible type of the abstract type.
    fn engine_result(&self, ty: &Type, fetched: &FetchedValue, is_item: bool) -> Outcome<EngineResult> {
        let value = &fetched.value;
        if value.is_null() {
            // The type of a field comes without its non-null.
            if ty.is_non_null() || (!is_item && self.parameters.step_info.ty.is_non_null()) {
                self.parameters.request.note_failure();
            }
            return Ok(EngineResult::Null);
        }
        if let Some(parent) = ParentFieldValue::of(value) {
            let object = parent.parameters.current_object_engine_result.clone();
            return Ok(EngineResult::Object(object));
        }
        let name = match ty {
            Type::Named(name) | Type::NonNullNamed(name) => name,
            Type::List(item_type) | Type::NonNullList(item_type) => return self.list_result(item_type, value),
        };
        match self.parameters.schema().schema().types.get(name) {
            Some(ExtendedType::Scalar(_) | ExtendedType::Enum(_)) => Ok(EngineResult::Leaf(value.clone())),
            Some(ExtendedType::Object(object_type)) => {
                Ok(EngineResult::Object(self.object(object_type.clone(), fetched)))
            }
            Some(abstract_type @ (ExtendedType::Interface(_) | ExtendedType::Union(_))) => {
                let object_type = self.object_type_of_value(name, abstract_type, value)?;
                Ok(EngineResult::Object(self.object(object_type, fetched)))
            }
            _ => Err(internal_error("ObjectEngineResult must wrap a GraphQLObjectType.")),
        }
    }

    /// The result for the value of a list type. Its cells are only made now if somebody has to have them.
    fn list_result(&self, item_type: &Type, value: &EngineValue) -> Outcome<EngineResult> {
        let EngineValue::List(items) = value else {
            return Err(Error::message(format!("Expected data to be an Iterable, was {}.", kind_of(value))));
        };
        let field = self.parameters.field()?;
        // The items of a list in a list belong to the answer of the outer one.
        let is_whole = !matches!(self.parameters.path().last(), Some(PathSegment::Index(_)));
        let is_plain = PlainValue::new(&self.parameters, field).is_some()
            || (is_whole && Selected::new(&self.parameters, field).is_some());
        if !is_plain {
            return Ok(EngineResult::List(self.cells(item_type, items)?));
        }
        let loaded = self.loaded().unwrap_or_default();
        Ok(EngineResult::PlainList(Arc::new(PlainList {
            builder: Self { loaded: Some(loaded.clone()), ..self.clone() },
            item_type: item_type.clone(),
            items: items.clone(),
            cells: OnceLock::new(),
            loaded,
            answer: OnceLock::new(),
        })))
    }

    /// The object type of a value whose field has the interface or union `name` as its type.
    fn object_type_of_value(
        &self,
        name: &Name,
        abstract_type: &ExtendedType,
        value: &EngineValue,
    ) -> Outcome<GraphQLObjectType> {
        let Some(data) = as_object_data(value) else {
            return Err(Error::message(match abstract_type.is_union() {
                true => {
                    format!("Invariant: expected engine result to be an `EngineObjectData` for union  named `{name}`. ")
                }
                false => format!(
                    "Invariant: expected engine result to be an `EngineObjectData` for interface named `{name}`."
                ),
            }));
        };
        let schema = self.parameters.schema().schema();
        let object_name = &data.object_type().name;
        let object_type = schema.get_object(object_name).filter(|_| schema.is_subtype(name, object_name));
        object_type.cloned().ok_or_else(|| {
            let is_visible = self.parameters.request.scoped_schema.schema().get_object(object_name).is_some();
            // A client must not learn the name of a type that its scope hides.
            let found = if is_visible { format!(" '{object_name}'") } else { String::new() };
            let message = format!("Runtime Object type{found} is not a possible type for '{name}'.");
            Error::message(message)
        })
    }

    /// The cells of the items of a list, in their order.
    fn cells(&self, item_type: &Type, items: &[EngineValue]) -> Outcome<Arc<[FieldCell]>> {
        items.iter().enumerate().map(|(index, item)| self.item(item_type, item, index)).collect()
    }

    /// The result store for an object value.
    ///
    /// A reference that still has to be resolved gives a pending store.
    fn object(&self, object_type: GraphQLObjectType, fetched: &FetchedValue) -> ObjectEngineResult {
        if let Some(lazy) = as_object_data(&fetched.value).as_ref().and_then(LazyEngineObjectData::of) {
            return resolve_lazy_object(&self.parameters, object_type, lazy, self.loaded());
        }
        let result = ObjectEngineResult::new(object_type);
        if let Some(loaded) = self.loaded() {
            result.set_loaded(loaded);
        }
        self.parameters.request.add_result(&result);
        result
    }

    /// The cell of a list item, with its result and the access check of its type. If the item does not fit
    /// the type, the cell has the failure.
    /// The access check only starts when the item is known.
    fn item(&self, item_type: &Type, item: &EngineValue, index: usize) -> Outcome<FieldCell> {
        // A wrong item is only an error of itself, unlike upstream, where the whole list fails.
        let result = self.item_result(item_type, item, index)?.unwrap_or_else(|failure| {
            self.parameters.request.note_failure();
            Value::Failed(failure)
        });
        let raw = result.clone().map(|result| Ok(SlotValue::Raw(result)))?;

        let parameters = self.parameters.clone();
        let check_item = move |result: Outcome<Arc<FieldResolutionResult>>| match result {
            Ok(result) => check_list_item(&parameters, &result, index),
            Err(_) => Ok(Value::Ready(SlotValue::Null)),
        };
        // One that is for another check starts when somebody asks for it, see `start_field_check`.
        let is_for_check = self.parameters.plan.query_plan.is_for_checker;
        let check = match is_for_check {
            true => result.when_asked().then(check_item)?,
            false => self.parameters.scope().drive(result.then(check_item)?),
        };
        Ok(FieldCell::from([raw, check]))
    }

    /// The result of a list item. The inner `Err` is what is wrong with the item, the outer one a mistake in the engine.
    fn item_result(&self, item_type: &Type, item: &EngineValue, index: usize) -> Outcome<Outcome<FieldResult>> {
        if let Some(failure) = FailedItem::of(item) {
            return Ok(Err(failure));
        }
        let fetched = to_fetched_value(item.clone());
        if !item_type.is_list() {
            return Ok(self.build(item_type, fetched, true));
        }
        // The items of a list in a list are below the place of that list.
        let builder = Self { parameters: self.parameters.for_list_item(index)?, loaded: self.loaded.clone() };
        Ok(builder.build(item_type, fetched, true))
    }
}

/// Starts the access check for the type of a list item, if the item is an object whose type has one.
fn check_list_item(
    parameters: &Arc<ExecutionParameters>,
    result: &Arc<FieldResolutionResult>,
    index: usize,
) -> Outcome<CheckValue> {
    let EngineResult::Object(object) = &result.engine_result else { return Ok(Value::Ready(SlotValue::Null)) };
    let checker = parameters.request.dispatcher_registry.type_checker(&object.object_type().name);
    if checker.is_none() {
        return Ok(Value::Ready(SlotValue::Null));
    }
    let parameters = parameters.for_list_item(index)?;
    let environment = DataFetchingEnvironment::new(&parameters)?;
    type_check(&parameters, &environment, object, result)
}

/// An item of a list that could not be made. The other items stay.
pub(crate) struct FailedItem(Error);
impl FailedItem {
    /// The value to put into the list.
    pub fn value(failure: Error) -> EngineValue {
        EngineValue::Opaque(Arc::new(Self(failure)))
    }
    fn of(value: &EngineValue) -> Option<Error> {
        let EngineValue::Opaque(value) = value else { return None };
        value.downcast_ref().map(|Self(failure)| failure.clone())
    }
}

/// Names the kind of a value, for error messages.
pub(crate) fn kind_of(value: &EngineValue) -> &'static str {
    match value {
        EngineValue::Null => "null",
        EngineValue::Scalar(_) => "a scalar",
        EngineValue::List(_) => "a list",
        EngineValue::Object(_) => "an object",
        EngineValue::NodeReference(_) => "a node reference",
        EngineValue::RootFieldReference(_) => "a root field reference",
        EngineValue::Opaque(_) => "an opaque value",
    }
}

/// The result can be used at once. It is completed in the background.
fn resolve_lazy_object(
    parameters: &Arc<ExecutionParameters>,
    object_type: GraphQLObjectType,
    lazy: LazyEngineObjectData,
    loaded: Option<Arc<LoadedTogether>>,
) -> ObjectEngineResult {
    let result = ObjectEngineResult::new_pending(object_type.clone());
    if let Some(loaded) = &loaded {
        result.set_loaded(loaded.clone());
    }
    parameters.request.add_result(&result);
    let (parameters, pending) = (parameters.clone(), result.clone());
    parameters.scope().clone().begin(async move {
        let data = match find_node(loaded.as_deref(), &lazy).await {
            Some(data) => data.map(Some),
            None => resolve_lazy_data(&parameters, &lazy).await,
        };
        if !matches!(pending.resolution(), Value::Pending(_)) {
            // It failed because an access check waited for itself through this object.
            return;
        }
        if !matches!(data, Ok(Some(_))) {
            parameters.request.note_failure();
        }
        let resolved = match data {
            Ok(Some(data)) => pending.resolve_to_data(data),
            Ok(None) => pending.resolve_to_null(),
            Err(failure) => pending.resolve_to_error(failure),
        };
        if let Err(failure) = resolved {
            log::error!("Uncaught error in request scope: {failure:?}");
        }
    });
    result
}

/// The data of a node that was loaded with the others in its list.
async fn find_node(
    loaded: Option<&LoadedTogether>,
    lazy: &LazyEngineObjectData,
) -> Option<Outcome<Arc<dyn EngineObjectData>>> {
    match loaded?.find(&What::Data, &lazy.clone().data()).await? {
        Ok(data) => as_object_data(&data).map(Ok),
        Err(failure) => Some(Err(failure)),
    }
}

/// Resolves a reference with the selections on the current field. Gives `None` if the object turns out to be null.
async fn resolve_lazy_data(
    parameters: &Arc<ExecutionParameters>,
    lazy: &LazyEngineObjectData,
) -> Outcome<Option<Arc<dyn EngineObjectData>>> {
    let context = parameters.engine_execution_context();
    let is_root_field = matches!(lazy, LazyEngineObjectData::RootField(_));
    let selections = engine_selection_set(parameters, &context, is_root_field)?;
    let selections = selections.ok_or_else(|| internal_error("Expected selections for an object"))?;
    lazy.resolve_to_object(&selections, &context).await
}

/// Fetches the fields of the objects in a list, or in lists in it.
///
/// The failure of an item does not fail the others. With `start_checks`, the access checks of the items start too, if
/// they did not yet.
fn fetch_list_items(
    cells: &[FieldCell],
    item_type: &Type,
    field: &Arc<CollectedField>,
    parameters: &Arc<ExecutionParameters>,
    start_checks: bool,
    waiters: &Waiters,
) -> Outcome<()> {
    let definition = parameters.schema().schema().types.get(item_type.inner_named_type());
    if matches!(definition, Some(ExtendedType::Scalar(_) | ExtendedType::Enum(_))) {
        // The items of a leaf list are complete already.
        return Ok(());
    }
    // The failure of an item is reported when it is completed.
    let waiters = Waiters { is_quiet: true, ..waiters.clone() };
    for (index, cell) in cells.iter().enumerate() {
        let item_parameters = parameters.for_list_item(index)?;
        if start_checks {
            parameters.scope().drive(cell.get_value(ACCESS_CHECK_SLOT));
        }
        // The results of items are always there.
        if let Ok(result) = cell.get_value(RAW_VALUE_SLOT).into_completed().and_then(raw_result) {
            fetch_nested_object(&result, item_type, field, &item_parameters, start_checks, &waiters)?;
        }
    }
    Ok(())
}

/// Fetches what is below the items of a list that was left out because it is in memory, if a value in it is not what
/// the schema promises. Then `field_completer` can report what is wrong, as for any other list.
pub(crate) fn fetch_plain_list(
    parameters: &Arc<ExecutionParameters>,
    field: &Arc<CollectedField>,
    list: &PlainList,
) -> Outcome<()> {
    let cells = list.cells()?;
    in_background(|waiters| fetch_list_items(&cells, &list.item_type, field, parameters, true, waiters))
}

/// Loads everything below a list in one step, and makes the JSON of it. If something is not as it should be, the list
/// takes the usual way after that, which finds what was loaded.
///
/// `false` if nothing was started, so that the caller has to fetch the items.
fn answer_together(
    parameters: &Arc<ExecutionParameters>,
    field: &Arc<CollectedField>,
    list: &Arc<PlainList>,
    value: &EngineValue,
    waiters: &Waiters,
) -> bool {
    if Selected::new(parameters, field).is_none() {
        return false;
    }
    let answer = Arc::new(Answer { field: field.clone(), json: SetOnce::new() });
    if list.answer.set(answer.clone()).is_err() {
        // Another place with the same list is doing it. The same selections wait for its answer, and others go through
        // the items and find what it loads.
        return list.answer_of(field).is_some();
    }
    let (parameters, field, list) = (parameters.clone(), field.clone(), list.clone());
    let (value, waiters) = (value.clone(), waiters.clone());
    parameters.scope().clone().begin(async move {
        let finish = |json: Option<JsonValue>| {
            if json.is_none() {
                let fetch = |cells: Arc<[FieldCell]>| {
                    fetch_list_items(&cells, &list.item_type, &field, &parameters, true, &waiters)
                };
                waiters.check(list.cells().and_then(fetch));
            }
            let _ = answer.json.set(Mutex::new(json));
        };
        let answering = pin!(answer_of_list(&parameters, &field, &list, value));
        match select(answering, pin!(list.loaded.failed())).await {
            Either::Left((json, _)) => finish(json),
            Either::Right((_, answering)) => {
                // A failure can be the whole response, so it does not wait for what is still being loaded.
                finish(None);
                answering.await;
            }
        }
    });
    true
}

/// The JSON of the list, or `None` if it has to take the usual way.
async fn answer_of_list(
    parameters: &Arc<ExecutionParameters>,
    field: &Arc<CollectedField>,
    list: &PlainList,
    value: EngineValue,
) -> Option<JsonValue> {
    let selected = Selected::new(parameters, field)?;
    let values = FieldValues::new(selected, parameters, field, &parameters.step_info.ty, vec![value], &list.loaded)?;
    // Whoever has the cells by now can have started to load the items. Whoever gets them later finds what is announced.
    if list.cells.get().is_some() {
        return None;
    }
    values.answer().await?.pop()
}

/// The parameters to execute the fields of an object that a field resolved to. A `@parent` field goes back to the
/// place of the object that contains the current one.
fn parameters_of_object(
    parameters: &Arc<ExecutionParameters>,
    field: &Arc<CollectedField>,
    object: &ObjectEngineResult,
    source: &EngineValue,
) -> Outcome<Arc<ExecutionParameters>> {
    if !is_parent_field(parameters.step_info.field_definition()?) {
        return parameters.for_object_traversal(field, object, source);
    }
    let Some(parent) = ParentFieldValue::of(source) else {
        return Err(internal_error(format!("Expected ParentFieldValue but got {}", kind_of(source))));
    };
    parameters.for_parent_field_traversal(field, &parent.parameters)
}

/// Fetches the fields of the object, or of the objects in the list, that a field resolved to.
///
/// Leaves, nulls and lists that are in memory have nothing below them that has to be fetched.
fn fetch_nested_object(
    result: &FieldResolutionResult,
    ty: &Type,
    field: &Arc<CollectedField>,
    parameters: &Arc<ExecutionParameters>,
    start_checks: bool,
    waiters: &Waiters,
) -> Outcome<()> {
    match (&result.engine_result, ty) {
        (EngineResult::List(cells), Type::List(item_type) | Type::NonNullList(item_type)) => {
            fetch_list_items(cells, item_type, field, parameters, start_checks, waiters)
        }
        (EngineResult::PlainList(list), Type::List(item_type) | Type::NonNullList(item_type)) => {
            let plain = PlainValue::new(parameters, field);
            if plain.is_some_and(|plain| plain.is_in_memory(&result.original_source)) {
                return Ok(());
            }
            if answer_together(parameters, field, list, &result.original_source, waiters) {
                return Ok(());
            }
            fetch_list_items(&list.cells()?, item_type, field, parameters, start_checks, waiters)
        }
        (EngineResult::Object(object), _) => {
            let source = &result.original_source;
            let object_parameters = parameters_of_object(parameters, field, object, source)?;
            let mode = mode_for(parameters, object.object_type());
            if !needs_new_stack(parameters) {
                return dispatch_object(&object_parameters, mode, waiters);
            }
            let waiters = waiters.clone();
            parameters.scope().spawn_task(async move {
                waiters.check(dispatch_object(&object_parameters, mode, &waiters));
            });
            Ok(())
        }
        (EngineResult::List(_) | EngineResult::PlainList(_), _) => {
            Err(internal_error("Expected iterable engineResult only for a list type"))
        }
        (EngineResult::Null | EngineResult::Leaf(_), _) => Ok(()),
    }
}
