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
use std::sync::{Arc, OnceLock};

use apollo_compiler::ast::Type;
use apollo_compiler::schema::ExtendedType;
use cortenql_errors::throwable::Throwable;
use cortenql_graphql::extensions::is_parent_field;

use crate::api::checker_result::CheckerResult;
use crate::api::engine_object_data::{EngineObjectData, GraphQLObjectType};
use crate::api::engine_value::EngineValue;
use crate::api::required_selection_set::RequiredSelectionSetId;
use crate::runtime::exceptions::{FieldFetchingException, InternalEngineException, UnresolvedTypeException};
use crate::runtime::execution::check_waits::Awaited;
use crate::runtime::execution::collect_fields::CollectedField;
use crate::runtime::execution::field_completer::makes_object_null;
use crate::runtime::execution::field_helpers::{
    collect_fields, engine_selection_set, find_required_plan, illegal_state, needs_new_stack, result_key,
    result_or_failure_key, to_fetched_value, ResolvedVariables, VariableSource,
};
use crate::runtime::execution::field_resolution_result::{EngineResult, FetchedValue, FieldResolutionResult};
use crate::runtime::execution::object_engine_result::{
    FieldCell, ObjectEngineResult, SlotValue, ACCESS_CHECK_SLOT, RAW_VALUE_SLOT,
};
use crate::runtime::execution::parameters::{ChildQueryPlanTarget, ExecutionParameters, ParentFieldValue};
use crate::runtime::execution::plain_fields::{PlainObject, PlainValue};
#[cfg(test)]
use crate::runtime::execution::probe::Step;
use crate::runtime::execution::request_scope::RequestScope;
use crate::runtime::incremental::defer::ExecutionPlan;
use crate::runtime::object_data::lazy::{as_object_data, LazyEngineObjectData};
use crate::runtime::query_plan::QueryPlan;
use crate::runtime::resolvers::access_check_runner::{combine_with_type_check, field_check, type_check, CheckValue};
use crate::runtime::resolvers::data_fetcher::{data_fetcher_for, field_location, DataFetchingEnvironment};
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

/// What fetching something gives, at different points in time.
#[derive(Clone)]
struct Dispatch<T> {
    /// The thing itself.
    shallow: Value<T>,
    /// Also everything below it.
    deep: Value<()>,
    /// The same, without what `@defer` leaves for later. The next mutation does not wait for that.
    non_deferred: Value<()>,
}
impl Dispatch<()> {
    /// A dispatch with nothing left to wait for.
    fn done() -> Self {
        Self { shallow: Value::Ready(()), deep: Value::Ready(()), non_deferred: Value::Ready(()) }
    }
    /// Turns a pending dispatch into a dispatch of pending parts. If `dispatch` fails, all three parts fail.
    fn flatten(dispatch: Value<Self>) -> Outcome<Self> {
        Ok(Self {
            shallow: dispatch.clone().and_then(|dispatch| Ok(dispatch.shallow))?,
            deep: dispatch.clone().and_then(|dispatch| Ok(dispatch.deep))?,
            non_deferred: dispatch.and_then(|dispatch| Ok(dispatch.non_deferred))?,
        })
    }
}

/// Fetches the selected fields of the current object, and everything below them.
///
/// The returned value is done when all of it is fetched, including deferred fields. Failures of single
/// fields are stored with the fields and do not fail it. `Err` means that fetching could not start.
pub fn fetch_object(parameters: &Arc<ExecutionParameters>, mode: ExecutionMode) -> Outcome<Value<()>> {
    Ok(dispatch_object(parameters, mode)?.deep)
}

/// Objects that only group mutations are executed like the mutation type itself.
fn mode_for(parameters: &ExecutionParameters, object_type: &GraphQLObjectType) -> ExecutionMode {
    match parameters.request.full_schema.is_mutation_namespace_type(&object_type.name) {
        true => ExecutionMode::Serial,
        false => ExecutionMode::Normal,
    }
}

/// Starts the fields of the current object.
///
/// Calls `set_fields_resolved` on the object when its own fields are fetched.
fn dispatch_object(parameters: &Arc<ExecutionParameters>, mode: ExecutionMode) -> Outcome<Dispatch<()>> {
    #[cfg(test)]
    parameters.request.probe.step(Step::FetchObject, parameters)?;
    let dispatch = dispatch_fields(parameters, mode)?;
    let object = parameters.current_object_engine_result.clone();
    let resolved = dispatch.shallow.clone().then(move |_| {
        object.set_fields_resolved();
        Ok(Value::Ready(()))
    })?;
    let deep = parameters.scope().wait_all([&resolved, &dispatch.deep]);
    Ok(Dispatch { deep, ..dispatch })
}

/// Collects the fields of the current object and starts them, together or one after another.
///
/// With `@defer`, `non_deferred` only waits for the fields that belong to the current result.
fn dispatch_fields(parameters: &Arc<ExecutionParameters>, mode: ExecutionMode) -> Outcome<Dispatch<()>> {
    let object_type = parameters.current_object_engine_result.object_type().clone();
    let collected = collect_fields(&object_type, parameters)?;
    if mode == ExecutionMode::Serial {
        // Validation does not allow a `@defer` here, so all fields belong to one result.
        let fields = collected.fields.values().cloned().collect();
        return dispatch_serially(parameters.clone(), object_type, fields);
    }
    if !collected.requires_execution_plan(&parameters.defer_usages) {
        return dispatch_together(parameters, &object_type, collected.fields.values());
    }
    let dispatches = start_fields(parameters, &object_type, collected.fields.values())?;
    let all = wait_for_all(parameters.scope(), &dispatches);
    let plan = ExecutionPlan::new(&collected.fields, &parameters.defer_usages);
    let dispatches = collected.fields.keys().zip(&dispatches).filter(|(name, _)| plan.fields.contains_key(*name));
    Ok(Dispatch { non_deferred: Value::wait_all(dispatches.map(|(_, dispatch)| &dispatch.non_deferred)), ..all })
}

/// Starts all of the fields that have something to do. If the object is a node that is not loaded yet, the fields
/// that are only read from it wait for it together, and not each on its own.
fn dispatch_together<'a>(
    parameters: &Arc<ExecutionParameters>,
    object_type: &GraphQLObjectType,
    fields: impl Iterator<Item = &'a Arc<CollectedField>>,
) -> Outcome<Dispatch<()>> {
    let scope = parameters.scope();
    let resolution = parameters.current_object_engine_result.resolution();
    if !matches!(resolution, Value::Pending(_)) {
        let fields = without_plain_fields(parameters, fields);
        return Ok(wait_for_all(scope, &start_fields(parameters, object_type, fields)?));
    }
    let (waiting, others): (Vec<_>, Vec<_>) = fields.partition(|field| is_only_read(parameters, object_type, field));
    if waiting.is_empty() {
        return Ok(wait_for_all(scope, &start_fields(parameters, object_type, others)?));
    }
    // A task of its own, because the resolvers of other fields can wait for these ones.
    let waiting = scope.start({
        let (parameters, object_type) = (parameters.clone(), object_type.clone());
        let waiting: Vec<_> = waiting.into_iter().cloned().collect();
        async move {
            // If this failed, the fields find that out themselves.
            let _ = resolution.wait().await;
            let waiting = without_plain_fields(&parameters, waiting.iter());
            let dispatches = start_fields(&parameters, &object_type, waiting)?;
            Ok(wait_for_all(parameters.scope(), &dispatches))
        }
    });
    let others = wait_for_all(scope, &start_fields(parameters, object_type, others)?);
    Ok(wait_for_all(scope, &[Dispatch::flatten(waiting)?, others]))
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
) -> Outcome<Vec<Dispatch<SlotValue>>> {
    let fields = fields.into_iter();
    let mut dispatches = Vec::with_capacity(fields.size_hint().0);
    for field in fields {
        let field_parameters = parameters.for_field(object_type, field)?;
        match resolve_field(&field_parameters, field, true) {
            Ok(dispatch) => dispatches.push(dispatch),
            Err(failure) => {
                // Others may wait for the fields that have started.
                parameters.scope().drive(wait_for_all(parameters.scope(), &dispatches).deep);
                return Err(failure);
            }
        }
    }
    Ok(dispatches)
}

/// One dispatch that is done when all of the given ones are, part by part.
fn wait_for_all<T: Clone + Send + Sync + 'static>(scope: &RequestScope, dispatches: &[Dispatch<T>]) -> Dispatch<()> {
    Dispatch {
        shallow: Value::wait_all(dispatches.iter().map(|dispatch| &dispatch.shallow)),
        deep: scope.wait_all(dispatches.iter().map(|dispatch| &dispatch.deep)),
        non_deferred: Value::wait_all(dispatches.iter().map(|dispatch| &dispatch.non_deferred)),
    }
}

/// Each field starts when the one before it is done, with everything below it that is not deferred.
/// If one fails or makes the object null, the fields after it are not executed. Each has a query result of its own,
/// because the field before it can have changed what is in there.
fn dispatch_serially(
    parameters: Arc<ExecutionParameters>,
    object_type: GraphQLObjectType,
    fields: VecDeque<Arc<CollectedField>>,
) -> Outcome<Dispatch<()>> {
    let all = serial_step(parameters, object_type, fields, Vec::new())?;
    Dispatch::flatten(all)
}
/// Starts fields from the front of `fields` until one has to wait, then goes on when that one is done.
/// `dispatches` are the fields that were started so far.
fn serial_step(
    parameters: Arc<ExecutionParameters>,
    object_type: GraphQLObjectType,
    mut fields: VecDeque<Arc<CollectedField>>,
    mut dispatches: Vec<Dispatch<SlotValue>>,
) -> Outcome<Value<Dispatch<()>>> {
    while let Some(field) = fields.pop_front() {
        let mut dispatch =
            resolve_field(&parameters.with_new_query_result().for_field(&object_type, &field)?, &field, true)?;
        // What is deferred goes on while the next field runs.
        dispatch.deep = parameters.scope().drive(dispatch.deep);
        let non_deferred = dispatch.non_deferred.clone();
        dispatches.push(dispatch);
        // A resolver that runs a mutation reads each field on its own, so there is no object that becomes null.
        let decides = !fields.is_empty() && !parameters.is_child_plan;
        let object_is_null = {
            let parameters = parameters.clone();
            non_deferred.and_then(move |()| match decides {
                true => makes_object_null(&parameters, &field),
                false => Ok(Value::Ready(false)),
            })?
        };
        match object_is_null {
            Value::Ready(false) => {}
            Value::Ready(true) => skip_fields(&parameters, &object_type, &mut fields)?,
            Value::Failed(failure) => return Ok(Value::Failed(failure)),
            pending => {
                return pending.and_then(move |object_is_null| {
                    if object_is_null {
                        skip_fields(&parameters, &object_type, &mut fields)?;
                    }
                    serial_step(parameters, object_type, fields, dispatches)
                })
            }
        }
    }
    Ok(Value::Ready(wait_for_all(parameters.scope(), &dispatches)))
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
/// With `resolve_nested` the objects below the field are fetched too.
///
/// If the arguments of the field are invalid, such as a null variable for a non-null one, the failure is its result.
/// That only concerns this field, and `field_completer` reports it.
fn resolve_field(
    parameters: &Arc<ExecutionParameters>,
    field: &Arc<CollectedField>,
    resolve_nested: bool,
) -> Outcome<Dispatch<SlotValue>> {
    if let Err(failure) = parameters.step_info.arguments() {
        parameters.request.note_failure();
        let key = result_or_failure_key(parameters, field);
        let failed = || Ok([Value::Failed(failure), Value::Ready(SlotValue::Null)]);
        parameters.current_object_engine_result.compute_if_absent(&key, failed)?;
        let Dispatch { deep, non_deferred, .. } = Dispatch::done();
        return Ok(Dispatch { shallow: Value::Ready(SlotValue::Null), deep, non_deferred });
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
    let mut is_new = false;
    let result = parameters.current_object_engine_result.compute_if_absent(&key, || {
        is_new = true;
        launch_field_child_plans(parameters, field, &environment, |plan| !(is_for_check && plan.is_for_checker))?;
        let (result, check) = match is_parent {
            true => fetch_parent_field(parameters, field, &environment)?,
            false => fetch_field(parameters, &after, field, &environment),
        };
        Ok([result.map(|result| Ok(SlotValue::Raw(result)))?, check])
    })?;
    // Otherwise the checks run already, if there are any.
    let start_checks = !is_new && !is_for_check;
    if start_checks {
        let check = parameters.current_object_engine_result.get_value(&key, ACCESS_CHECK_SLOT);
        parameters.scope().drive(check);
    }

    let nested = {
        let (parameters, field) = (after, field.clone());
        result.clone().then(move |outcome| match outcome.and_then(raw_result) {
            Ok(result) if resolve_nested => {
                let ty = parameters.step_info.ty.clone();
                fetch_nested_object(&result, &ty, &field, &parameters, start_checks).map(Value::Ready)
            }
            _ => Ok(Value::Ready(Dispatch::done())),
        })?
    };
    let nested = Dispatch::flatten(nested)?;
    Ok(Dispatch { shallow: result, deep: nested.deep, non_deferred: nested.non_deferred })
}

/// Fetches a field that was left out because it is in memory, if its value is not what the schema promises. Then
/// it has a result like any other field, and `field_completer` can report what is wrong.
pub(crate) fn fetch_plain_field(parameters: &Arc<ExecutionParameters>, field: &Arc<CollectedField>) -> Outcome<()> {
    let object_type = parameters.current_object_engine_result.object_type();
    let dispatch = resolve_field(&parameters.for_field(object_type, field)?, field, true)?;
    parameters.scope().drive(dispatch.deep);
    Ok(())
}

/// The field result in a raw value slot. A null slot gives an empty result; a checker result or a field that was
/// skipped is an illegal state.
pub(crate) fn raw_result(slot: SlotValue) -> Outcome<Arc<FieldResolutionResult>> {
    match slot {
        SlotValue::Raw(result) => Ok(result),
        SlotValue::Null => Ok(Arc::default()),
        SlotValue::Skipped => Err(illegal_state("The field was not executed, because a field before it failed")),
        SlotValue::Checker(_) => Err(illegal_state("Expected raw slot to contain a FieldResolutionResult")),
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
    resolve_field(parameters, field, false)?.deep.wait().await?;
    let object = &parameters.current_object_engine_result;
    let type_name = object.object_type().name.as_str();
    let selections = cortenql_graphql::parsed_selections::ParsedSelections {
        type_name: type_name.to_owned(),
        selections: parameters.selection_set.to_ast(parameters.schema().schema()),
        fragments: (*parameters.plan.query_plan.fragments.source).clone(),
    };
    let variables = (*parameters.plan.coerced_variables).clone();
    let selections = parameters.request.selection_set_factory.from_parsed(selections, variables)?;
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
        let target = if Some(id) == object_selections {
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

    let (parameters, plan, resolved) = (parameters.clone(), plan.clone(), resolved.clone());
    parameters.scope().clone().launch(async move {
        let (current_result, query_result) = parameters.child_plan_variable_results(&plan, &target);
        let source = VariableSource {
            context: parameters.engine_execution_context(),
            arguments: match &target {
                // The check of a type does not know the field that gave the object.
                ChildQueryPlanTarget::ResolvedFieldObjectResult { .. } => Arc::default(),
                _ => parameters.step_info.arguments()?,
            },
            current_result,
            query_result,
            resolved,
        };
        let variables = source.resolve(&plan).await?;
        let child = parameters.for_child_plan(&plan, variables, target)?;
        let mode = mode_for(&child, child.current_object_engine_result.object_type());
        fetch_object(&child, mode)?.wait().await
    });
    Ok(())
}

/// Gives the result and the access check. A failure of the engine is in both.
fn fetch_field(
    parameters: &Arc<ExecutionParameters>,
    after: &Arc<ExecutionParameters>,
    field: &Arc<CollectedField>,
    environment: &Arc<DataFetchingEnvironment>,
) -> (FieldResult, CheckValue) {
    try_fetch_field(parameters, after, field, environment).unwrap_or_else(|failure| {
        let location = field_location(parameters, field);
        let failure = InternalEngineException::wrap(failure, parameters.path().clone(), location);
        (Value::Failed(failure.clone()), Value::Failed(failure))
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

/// Starts the access check and the data fetcher of a field, and builds the result of the fetched value.
///
/// The returned check combines the check of the field with that of the type it resolved to. Fields of
/// mutations and subscriptions only run their data fetcher after the field check passed. `after` are the parameters
/// for what happens once the data fetcher is done.
fn try_fetch_field(
    parameters: &Arc<ExecutionParameters>,
    after: &Arc<ExecutionParameters>,
    field: &Arc<CollectedField>,
    environment: &Arc<DataFetchingEnvironment>,
) -> Outcome<(FieldResult, CheckValue)> {
    let field_check = start_field_check(parameters, field, environment)?;
    // A mutation must not run without access. Other fields are fetched while the check runs.
    let is_gated = is_mutation_or_subscription_field(parameters)?;
    let gate = is_gated.then(|| field_check.clone());
    let mut fetched = fetch_value(parameters, field, environment, gate)?;
    if is_gated && field.field_name() != "__typename" {
        let request = parameters.request.clone();
        fetched = fetched.then(move |fetched| {
            request.forget_loaded();
            Ok(Value::from_outcome(fetched))
        })?;
    }

    let field_type = parameters.step_info.unwrapped_non_null_type();
    let result = resolution_result(after, field, &field_type, fetched)?;
    let check = combine_with_type_check(after, environment, field_check.clone(), &field_type, result.clone())?;
    Ok((result, check))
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

/// Runs the data fetcher. With a gate, only if that check succeeds, and otherwise gives null.
///
/// The errors are taken out of the value, and a failure is wrapped in a `FieldFetchingException`.
fn fetch_value(
    parameters: &Arc<ExecutionParameters>,
    field: &Arc<CollectedField>,
    environment: &Arc<DataFetchingEnvironment>,
    gate: Option<CheckValue>,
) -> Outcome<Value<FetchedValue>> {
    #[cfg(test)]
    parameters.request.probe.step(Step::FetchField, parameters)?;
    let fetcher = data_fetcher_for(parameters, field.field_name());
    #[cfg(test)]
    let fetcher = parameters.request.probe.fetcher(fetcher, environment);
    let environment = environment.clone();
    let fetch = move || fetcher.get(&environment).unwrap_or_else(Value::Failed);
    let subscription = parameters.request.subscription.clone();
    let raw = match gate {
        None => fetch(),
        Some(check) => check.then(move |check| match check_failure(check) {
            Some(_) => {
                if let Some(step) = subscription {
                    step.refuse();
                }
                Ok(Value::Ready(EngineValue::Null))
            }
            None => Ok(fetch()),
        })?,
    };
    raw.then(to_fetched(parameters, field))
}

/// Gives a function that unwraps a fetched value, or wraps the failure of the data fetcher with the
/// path and location of the field.
fn to_fetched(
    parameters: &Arc<ExecutionParameters>,
    field: &Arc<CollectedField>,
) -> impl FnOnce(Outcome<EngineValue>) -> Outcome<Value<FetchedValue>> + Send + 'static {
    let (parameters, field) = (parameters.clone(), field.clone());
    move |value| {
        Ok(match value {
            Ok(value) => Value::Ready(to_fetched_value(value)),
            Err(failure) => {
                let location = field_location(&parameters, &field);
                Value::Failed(FieldFetchingException::wrap(failure, parameters.path().clone(), location))
            }
        })
    }
}

/// Why an access check does not allow access, if so.
pub(crate) fn check_failure(check: Outcome<SlotValue>) -> Option<Throwable> {
    match check {
        // Nothing guards the field.
        Ok(SlotValue::Null) | Ok(SlotValue::Checker(CheckerResult::Success)) => None,
        Ok(SlotValue::Checker(CheckerResult::Error(error))) => Some(error.error()),
        // Whatever else is there, nobody allowed access.
        Ok(SlotValue::Raw(_) | SlotValue::Skipped) => Some(illegal_state("Expected the result of an access check")),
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
) -> Outcome<(FieldResult, CheckValue)> {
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
    let fetched = Value::Ready(to_fetched_value(value));
    Ok((resolution_result(parameters, field, &field_type, fetched)?, check))
}

/// Builds the result of a fetched value for the type of the field. A failure that has no path and
/// location yet gets those of the field.
fn resolution_result(
    parameters: &Arc<ExecutionParameters>,
    field: &Arc<CollectedField>,
    field_type: &Type,
    fetched: Value<FetchedValue>,
) -> Outcome<FieldResult> {
    let locate = {
        let (parameters, field) = (parameters.clone(), field.clone());
        move |failure| {
            parameters.request.note_failure();
            let location = field_location(&parameters, &field);
            InternalEngineException::wrap_unless_located(failure, parameters.path(), location)
        }
    };
    let builder = ResultBuilder { parameters: parameters.clone() };
    let field_type = field_type.clone();
    fetched
        // A failure is that of the value, and must not take the place of the access check.
        .and_then(move |fetched| Ok(builder.build(&field_type, fetched, false).unwrap_or_else(Value::Failed)))?
        .or_else(move |failure| Ok(Value::Failed(locate(failure))))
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
}
impl PlainList {
    /// One cell per item. Everybody gets the same ones.
    pub fn cells(&self) -> Outcome<Arc<[FieldCell]>> {
        self.cells.get_or_init(|| self.builder.cells(&self.item_type, &self.items)).clone()
    }
    /// The number of items.
    pub fn len(&self) -> usize {
        self.items.len()
    }
}

/// Makes an engine result of a fetched value.
#[derive(Clone)]
struct ResultBuilder {
    /// The parameters of the field that was fetched.
    parameters: Arc<ExecutionParameters>,
}
impl ResultBuilder {
    /// Builds the result for a value of type `ty`. `is_item` tells whether the value is in a list.
    fn build(&self, ty: &Type, fetched: FetchedValue, is_item: bool) -> Outcome<FieldResult> {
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
            Type::List(item_type) | Type::NonNullList(item_type) => {
                let EngineValue::List(items) = value else {
                    return Err(illegal_state(format!("Expected data to be an Iterable, was {}.", kind_of(value))));
                };
                return Ok(match PlainValue::new(&self.parameters, self.parameters.field()?).is_some() {
                    true => EngineResult::PlainList(Arc::new(PlainList {
                        builder: self.clone(),
                        item_type: (**item_type).clone(),
                        items: items.clone(),
                        cells: OnceLock::new(),
                    })),
                    false => EngineResult::List(self.cells(item_type, items)?),
                });
            }
        };
        let schema = self.parameters.schema().schema();
        let object_type = match schema.types.get(name) {
            Some(ExtendedType::Scalar(_) | ExtendedType::Enum(_)) => return Ok(EngineResult::Leaf(value.clone())),
            Some(ExtendedType::Object(object_type)) => object_type.clone(),
            Some(definition @ (ExtendedType::Interface(_) | ExtendedType::Union(_))) => {
                let data = as_object_data(value).ok_or_else(|| {
                    illegal_state(match definition.is_union() {
                        true => format!(
                            "Invariant: expected engine result to be an `EngineObjectData` for union  named `{name}`. "
                        ),
                        false => format!(
                            "Invariant: expected engine result to be an `EngineObjectData` for interface named \
                             `{name}`."
                        ),
                    })
                })?;
                let object_name = &data.object_type().name;
                let object_type = schema.get_object(object_name).filter(|_| schema.is_subtype(name, object_name));
                object_type.cloned().ok_or_else(|| {
                    let is_visible = self.parameters.request.scoped_schema.schema().get_object(object_name).is_some();
                    // A client must not learn the name of a type that its scope hides.
                    let found = if is_visible { format!(" '{object_name}'") } else { String::new() };
                    UnresolvedTypeException(format!("Runtime Object type{found} is not a possible type for '{name}'."))
                })?
            }
            _ => return Err(illegal_state("ObjectEngineResult must wrap a GraphQLObjectType.")),
        };
        Ok(EngineResult::Object(self.object(object_type, fetched)))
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
            let lazy = lazy.in_request(&self.parameters.request);
            return resolve_lazy_object(&self.parameters, object_type, lazy);
        }
        let result = ObjectEngineResult::new(object_type);
        self.parameters.request.add_result(&result);
        result
    }

    /// The cell of a list item, with its result and the access check of its type. If the item does not fit
    /// the type, the cell has the failure.
    /// The access check only starts when the item is known.
    fn item(&self, item_type: &Type, item: &EngineValue, index: usize) -> Outcome<FieldCell> {
        let fetched = to_fetched_value(item.clone());
        // A wrong item is only an error of itself, unlike upstream, where the whole list fails.
        let result = match FailedItem::of(item) {
            Some(failure) => Err(failure),
            None => self.build(item_type, fetched, true),
        };
        let result = result.unwrap_or_else(|failure| {
            self.parameters.request.note_failure();
            Value::Failed(failure)
        });
        let raw = result.clone().map(|result| Ok(SlotValue::Raw(result)))?;
        let parameters = self.parameters.clone();
        let is_for_check = parameters.plan.query_plan.is_for_checker;
        let check = if is_for_check { result.when_asked() } else { result };
        let check = check.then(move |result| {
            let Ok(result) = result else { return Ok(Value::Ready(SlotValue::Null)) };
            let EngineResult::Object(object) = &result.engine_result else {
                return Ok(Value::Ready(SlotValue::Null));
            };
            let registry = &parameters.request.dispatcher_registry;
            if registry.type_checker(&object.object_type().name).is_none() {
                return Ok(Value::Ready(SlotValue::Null));
            }
            let parameters = parameters.for_list_item(index)?;
            let environment = DataFetchingEnvironment::new(&parameters)?;
            type_check(&parameters, &environment, object, &result)
        })?;
        // One that is for another check starts when somebody asks for it, see `start_field_check`.
        let check = if is_for_check { check } else { self.parameters.scope().drive(check) };
        Ok(FieldCell::from([raw, check]))
    }
}

/// An item of a list that could not be made. The other items stay.
pub(crate) struct FailedItem(Throwable);
impl FailedItem {
    /// The value to put into the list.
    pub fn value(failure: Throwable) -> EngineValue {
        EngineValue::Opaque(Arc::new(Self(failure)))
    }
    fn of(value: &EngineValue) -> Option<Throwable> {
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
) -> ObjectEngineResult {
    let result = ObjectEngineResult::new_pending(object_type.clone());
    parameters.request.add_result(&result);
    let (parameters, pending) = (parameters.clone(), result.clone());
    parameters.scope().clone().launch(async move {
        let data = resolve_lazy_data(&parameters, &lazy).await;
        if !matches!(pending.resolution(), Value::Pending(_)) {
            // It failed because an access check waited for itself through this object.
            return Ok(());
        }
        if !matches!(data, Ok(Some(_))) {
            parameters.request.note_failure();
        }
        match data {
            Ok(Some(data)) => pending.resolve_to_data(data),
            Ok(None) => pending.resolve_to_null(),
            Err(failure) => pending.resolve_exceptionally(failure),
        }
    });
    result
}

/// Resolves a reference with the selections on the current field. Gives `None` if the object turns out to be null.
async fn resolve_lazy_data(
    parameters: &Arc<ExecutionParameters>,
    lazy: &LazyEngineObjectData,
) -> Outcome<Option<Arc<dyn EngineObjectData>>> {
    let context = parameters.engine_execution_context();
    let is_root_field = matches!(lazy, LazyEngineObjectData::RootField(_));
    let selections = engine_selection_set(parameters, &context, is_root_field)?;
    let selections = selections.ok_or_else(|| illegal_state("Expected selections for an object"))?;
    match lazy.resolve_data(&selections, &context).await? {
        Some(data) => LazyEngineObjectData::existing(data).await,
        None => Ok(None),
    }
}

/// Fetches the fields of the objects in a list, or in lists in it.
///
/// They are started in a task of their own. The failure of an item does not fail the dispatch. With `start_checks`,
/// the access checks of the items start too, if they did not yet.
fn fetch_list_items(
    cells: Arc<[FieldCell]>,
    item_type: &Type,
    field: &Arc<CollectedField>,
    parameters: &Arc<ExecutionParameters>,
    start_checks: bool,
) -> Outcome<Dispatch<()>> {
    let definition = parameters.schema().schema().types.get(item_type.inner_named_type());
    if matches!(definition, Some(ExtendedType::Scalar(_) | ExtendedType::Enum(_))) {
        // The items of a leaf list are complete already.
        return Ok(Dispatch::done());
    }
    let (item_type, field, parameters) = (item_type.clone(), field.clone(), parameters.clone());
    // On its own, so that the fields next to a long list do not have to wait for it.
    let items = parameters.scope().clone().start(async move {
        let mut dispatches = Vec::with_capacity(cells.len());
        for (index, cell) in cells.iter().enumerate() {
            let item_parameters = parameters.for_list_item(index)?;
            let (item_type, field) = (item_type.clone(), field.clone());
            if start_checks {
                parameters.scope().drive(cell.get_value(ACCESS_CHECK_SLOT));
            }
            let item = cell.get_value(RAW_VALUE_SLOT).map(move |raw| {
                fetch_nested_object(&*raw_result(raw)?, &item_type, &field, &item_parameters, start_checks)
            })?;
            // The failure of an item is reported when it is completed.
            let item = Dispatch::flatten(item.or_else(|_| Ok(Value::Ready(Dispatch::done())))?)?;
            dispatches.push(Dispatch {
                shallow: item.shallow.or_else(|_| Ok(Value::Ready(())))?,
                deep: item.deep.or_else(|_| Ok(Value::Ready(())))?,
                non_deferred: item.non_deferred.or_else(|_| Ok(Value::Ready(())))?,
            });
        }
        Ok(wait_for_all(parameters.scope(), &dispatches))
    });
    Dispatch::flatten(items)
}

/// Fetches what is below the items of a list that was left out because it is in memory, if a value in it is not what
/// the schema promises. Then `field_completer` can report what is wrong, as for any other list.
pub(crate) fn fetch_plain_list(
    parameters: &Arc<ExecutionParameters>,
    field: &Arc<CollectedField>,
    list: &PlainList,
) -> Outcome<()> {
    let dispatch = fetch_list_items(list.cells()?, &list.item_type, field, parameters, true)?;
    parameters.scope().drive(dispatch.deep);
    Ok(())
}

/// Notes that access checks wait for the object of a field, if they require the field and the object comes from a
/// reference to a root field. If the reference waits for one of these checks, the object fails.
fn note_waiting_checks(
    parameters: &Arc<ExecutionParameters>,
    object: &ObjectEngineResult,
    source: &EngineValue,
) -> Outcome<()> {
    let resolution = object.resolution();
    if !matches!(resolution, Value::Pending(_)) {
        return Ok(());
    }
    let reference = as_object_data(source).as_ref().and_then(LazyEngineObjectData::of);
    let checks = match reference {
        Some(LazyEngineObjectData::RootField(_)) => Awaited::checks_around(parameters)?,
        _ => return Ok(()),
    };
    if checks.is_empty() {
        return Ok(());
    }
    match parameters.request.caches.check_waits.wait(checks, Awaited::value(parameters)?) {
        Ok(waiting) => parameters.scope().launch(async move {
            let _ = resolution.wait().await;
            drop(waiting);
            Ok(())
        }),
        Err(failure) => object.resolve_exceptionally(failure)?,
    }
    Ok(())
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
) -> Outcome<Dispatch<()>> {
    match (&result.engine_result, ty) {
        (EngineResult::List(cells), Type::List(item_type) | Type::NonNullList(item_type)) => {
            fetch_list_items(cells.clone(), item_type, field, parameters, start_checks)
        }
        (EngineResult::PlainList(list), Type::List(item_type) | Type::NonNullList(item_type)) => {
            let plain = PlainValue::new(parameters, field);
            match plain.is_some_and(|plain| plain.is_in_memory(&result.original_source)) {
                true => Ok(Dispatch::done()),
                false => fetch_list_items(list.cells()?, item_type, field, parameters, start_checks),
            }
        }
        (EngineResult::Object(object), _) => {
            let source = &result.original_source;
            let object_parameters = if is_parent_field(parameters.step_info.field_definition()?) {
                let parent = ParentFieldValue::of(source)
                    .ok_or_else(|| illegal_state(format!("Expected ParentFieldValue but got {}", kind_of(source))))?;
                parameters.for_parent_field_traversal(field, &parent.parameters)?
            } else {
                parameters.for_object_traversal(field, object, source)?
            };
            note_waiting_checks(parameters, object, source)?;
            let mode = mode_for(parameters, object.object_type());
            if !needs_new_stack(parameters) {
                return dispatch_object(&object_parameters, mode);
            }
            let scope = parameters.scope().clone();
            Dispatch::flatten(parameters.scope().start_on_new_stack(async move {
                let dispatch = dispatch_object(&object_parameters, mode)?;
                // Whoever waits for these must not poll everything below them on its own stack either.
                let (deep, non_deferred) = (scope.drive(dispatch.deep), scope.drive(dispatch.non_deferred));
                Ok(Dispatch { deep, non_deferred, ..dispatch })
            }))
        }
        (EngineResult::List(_) | EngineResult::PlainList(_), _) => {
            Err(illegal_state("Expected iterable engineResult only for a list type"))
        }
        (EngineResult::Null | EngineResult::Leaf(_), _) => Ok(Dispatch::done()),
    }
}
