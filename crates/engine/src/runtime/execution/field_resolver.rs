//! Fetches the fields of objects and stores the results. `field_completer` makes the response of them.
//!
//! `fetch_object` collects the selected fields of the current object and starts each of them. A field
//! is fetched at most once per object: the first request writes the raw value and the access check into
//! the field's cell in the `ObjectEngineResult`, and later requests read that cell. Before the data
//! fetcher runs, the child plans of the field (what its resolver and checker require) are launched in
//! the background. The fetched value is turned into an `EngineResult`, and for objects and lists of
//! objects the fields below are fetched in the same way.
//!
//! Nothing here waits unless it has to: results are `Value`s, which are either ready or pending.
use std::collections::VecDeque;
use std::future::Future;
use std::sync::Arc;

use apollo_compiler::ast::Type;
use apollo_compiler::schema::ExtendedType;
use cortenql_errors::throwable::Throwable;
use cortenql_graphql::extensions::is_parent_field;

use crate::api::checker_result::CheckerResult;
use crate::api::data_fetching_environment::CortenQLDataFetchingEnvironment;
use crate::api::engine_execution_context::ExecutionHandle;
use crate::api::engine_object_data::{EngineObjectData, GraphQLObjectType};
use crate::api::engine_value::EngineValue;
use crate::api::required_selection_set::RequiredSelectionSetId;
use crate::api::resolution_policy::ResolutionPolicy;
use crate::deferred::deferred::Outcome;
use crate::runtime::exceptions::{FieldFetchingException, InternalEngineException, UnresolvedTypeException};
use crate::runtime::execution::collect_fields::CollectedField;
use crate::runtime::execution::field_helpers::{
    collect_fields, engine_selection_set, find_required_plan, illegal_state, needs_new_stack, result_key,
    to_fetched_value, unwrap_resolution_value, VariableSource,
};
use crate::runtime::execution::field_resolution_result::{EngineResult, FetchedValue, FieldResolutionResult};
use crate::runtime::execution::object_engine_result::{
    new_cell_with, FieldCell, Key, ObjectEngineResult, SlotValue, ACCESS_CHECK_SLOT, RAW_VALUE_SLOT,
};
use crate::runtime::execution::parameters::{
    ChildQueryPlanTarget, ExecutionOrigin, ExecutionParameters, ParentFieldValue,
};
use crate::runtime::execution::shadow::start_if_requested;
use crate::runtime::incremental::defer::ExecutionPlan;
use crate::runtime::instrumentation::{completed, dispatched, NodeFetchingParameters, Observation};
use crate::runtime::mat::{
    embedded_mat_source, is_field_mat_backed, is_node_mat_backed, node_initial_resolution_filter, selected_key_tree,
    FieldMat, KeyTree, LedgerReader, MatParameters, MatSource, NodeMat, SuppliedFields,
};
use crate::runtime::object_data::lazy::{as_object_data, LazyEngineObjectData, NodeEngineObjectDataImpl};
use crate::runtime::query_plan::QueryPlan;
use crate::runtime::resolvers::access_check_runner::{combine_with_type_check, field_check, type_check, CheckValue};
use crate::runtime::resolvers::data_fetcher::{
    data_fetcher_for, field_location, DataFetcher, DataFetcherResult, DataFetchingEnvironment, LedgerDataFetcher,
};
use crate::runtime::value::Value;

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
        Self { shallow: Value::Sync(()), deep: Value::Sync(()), non_deferred: Value::Sync(()) }
    }
    /// Turns a pending dispatch into a dispatch of pending parts. If `dispatch` fails, all three parts fail.
    fn flatten(dispatch: Value<Self>) -> Outcome<Self> {
        Ok(Self {
            shallow: dispatch.clone().flat_map(|dispatch| Ok(dispatch.shallow))?,
            deep: dispatch.clone().flat_map(|dispatch| Ok(dispatch.deep))?,
            non_deferred: dispatch.flat_map(|dispatch| Ok(dispatch.non_deferred))?,
        })
    }
}

/// Fetches the selected fields of the current object, and everything below them.
///
/// The returned value is done when all of it is fetched, including deferred fields. Failures of single
/// fields are stored with the fields and do not fail it. `Err` means that fetching could not start, for
/// example because an instrumentation failed.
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

/// Starts the fields of the current object, between the `begin_fetch_object` hooks of the instrumentation.
///
/// Completes the `field_resolution_state` of the object when its own fields are fetched. The
/// instrumentation is told that the object is complete when everything below it is fetched too.
fn dispatch_object(parameters: &Arc<ExecutionParameters>, mode: ExecutionMode) -> Outcome<Dispatch<()>> {
    let observation = parameters.constants.instrumentation.begin_fetch_object(parameters)?;
    dispatched(&observation)?;
    let dispatch = prepare_reader(parameters).and_then(|reader| {
        let parameters = parameters.clone();
        Dispatch::flatten(reader.map(move |reader| dispatch_fields(&parameters, mode, reader.as_ref()))?)
    });
    let dispatch = dispatch.inspect(|dispatch| {
        let object = parameters.current_object_engine_result.clone();
        dispatch.shallow.clone().on_completion(move |_| {
            object.field_resolution_state().complete(());
        });
    });
    let dispatch = match dispatch {
        Ok(dispatch) => dispatch,
        Err(failure) => {
            completed(&observation, Err(&failure))?;
            return Err(failure);
        }
    };
    if observation.is_none() {
        return Ok(dispatch);
    }
    let deep = dispatch.deep.then_compose(move |outcome| {
        completed(&observation, outcome.as_ref())?;
        Ok(Value::from_outcome(outcome))
    })?;
    Ok(Dispatch { deep, ..dispatch })
}

/// Materializes the selected fields of an object that was materialized. Gives a reader for them, or
/// `None` for other objects. A failure is reported by the fields that use the reader.
fn prepare_reader(parameters: &Arc<ExecutionParameters>) -> Outcome<Value<Option<LedgerReader>>> {
    let object = &parameters.current_object_engine_result;
    if object.mat_source().is_none() {
        return Ok(Value::Sync(None));
    }
    let or_failed = |reader: Outcome<LedgerReader>| match reader {
        Err(failure) if !failure.is_cancellation() => Ok(LedgerReader::failed(failure)),
        reader => reader,
    };
    // Most fields came with the object, so that there is nothing to wait for.
    let prepared = selected_key_tree(parameters).and_then(|shape| {
        let prepared = MatParameters::create_if_ready(object, &shape, parameters)?;
        Ok((shape, prepared))
    });
    let (shape, prepared) = match prepared {
        Ok((shape, prepared)) => (shape, prepared),
        Err(failure) => return Ok(Value::from_outcome(or_failed(Err(failure)).map(Some))),
    };
    if let Some(prepared) = prepared.as_ref().filter(|prepared| prepared.ledger.covers(&prepared.requested_shape)) {
        return Ok(Value::Sync(Some(prepared.reader())));
    }
    let parameters = parameters.clone();
    let reader = parameters.scope().clone().start_deferred(async move {
        let materialize = async {
            let prepared = match prepared {
                Some(prepared) => prepared,
                None => MatParameters::create(&parameters.current_object_engine_result, &shape, &parameters).await?,
            };
            let handle: Arc<dyn ExecutionHandle> = prepared.parameters.clone();
            prepared.ledger.ensure_coverage(&prepared.requested_shape, &handle).await?;
            Ok(prepared.reader())
        };
        or_failed(materialize.await).map(Some)
    });
    Ok(Value::from_deferred(reader))
}

/// Collects the fields of the current object and starts them, together or one after another.
///
/// `reader` gives the fields that were materialized with the object. With `@defer`, `non_deferred` only
/// waits for the fields that belong to the current result.
fn dispatch_fields(
    parameters: &Arc<ExecutionParameters>,
    mode: ExecutionMode,
    reader: Option<&LedgerReader>,
) -> Outcome<Dispatch<()>> {
    let object_type = parameters.current_object_engine_result.object_type().clone();
    let collected = collect_fields(&object_type, parameters)?;
    if mode == ExecutionMode::Serial {
        let fields = collected.fields.values().cloned().collect();
        return dispatch_serially(parameters.clone(), object_type, reader.cloned(), fields);
    }
    let mut dispatches = Vec::with_capacity(collected.fields.len());
    for field in collected.fields.values() {
        dispatches.push(resolve_field(&parameters.for_field(&object_type, field)?, field, reader, true)?);
    }
    let all = wait_for_all(&dispatches);
    if !collected.requires_execution_plan(&parameters.defer_usages) {
        return Ok(all);
    }
    let plan = ExecutionPlan::new(&collected.fields, &parameters.defer_usages);
    let dispatches = collected.fields.keys().zip(dispatches).filter(|(name, _)| plan.fields.contains_key(*name));
    let non_deferred: Vec<_> = dispatches.map(|(_, dispatch)| dispatch.non_deferred).collect();
    Ok(Dispatch { non_deferred: Value::wait_all(&non_deferred), ..all })
}

/// One dispatch that is done when all of the given ones are, part by part.
fn wait_for_all<T: Clone + Send + Sync + 'static>(dispatches: &[Dispatch<T>]) -> Dispatch<()> {
    let shallow: Vec<_> = dispatches.iter().map(|dispatch| dispatch.shallow.clone()).collect();
    let deep: Vec<_> = dispatches.iter().map(|dispatch| dispatch.deep.clone()).collect();
    let non_deferred: Vec<_> = dispatches.iter().map(|dispatch| dispatch.non_deferred.clone()).collect();
    Dispatch {
        shallow: Value::wait_all(&shallow),
        deep: Value::wait_all(&deep),
        non_deferred: Value::wait_all(&non_deferred),
    }
}

/// Each field starts when the one before it is done, with everything below it that is not deferred.
/// If one fails, the fields after it are not executed.
fn dispatch_serially(
    parameters: Arc<ExecutionParameters>,
    object_type: GraphQLObjectType,
    reader: Option<LedgerReader>,
    fields: VecDeque<Arc<CollectedField>>,
) -> Outcome<Dispatch<()>> {
    let all = serial_step(parameters, object_type, reader, fields, Vec::new())?;
    Dispatch::flatten(all)
}
/// Starts fields from the front of `fields` until one has to wait, then goes on when that one is done.
/// `dispatches` are the fields that were started so far.
fn serial_step(
    parameters: Arc<ExecutionParameters>,
    object_type: GraphQLObjectType,
    reader: Option<LedgerReader>,
    mut fields: VecDeque<Arc<CollectedField>>,
    mut dispatches: Vec<Dispatch<SlotValue>>,
) -> Outcome<Value<Dispatch<()>>> {
    while let Some(field) = fields.pop_front() {
        let dispatch = resolve_field(&parameters.for_field(&object_type, &field)?, &field, reader.as_ref(), true)?;
        let non_deferred = dispatch.non_deferred.clone();
        dispatches.push(dispatch);
        match non_deferred {
            Value::Sync(()) => {}
            Value::Failed(failure) => return Ok(Value::Failed(failure)),
            pending => {
                return pending.flat_map(move |()| serial_step(parameters, object_type, reader, fields, dispatches))
            }
        }
    }
    Ok(Value::Sync(wait_for_all(&dispatches)))
}

/// Fetches a field, unless that was done before. The parameters are those of the field.
///
/// `reader` reads the field from a materialization of the object, if it is in one. With `resolve_nested`
/// the objects below the field are fetched too. A `@parent` field is not reported to the
/// instrumentation as a field execution. A shadow execution is started here if one is requested.
///
/// Fails with an illegal state if the field carries a child plan that belongs to another field, unless
/// the kill switch for that check is on.
fn resolve_field(
    parameters: &Arc<ExecutionParameters>,
    field: &Arc<CollectedField>,
    reader: Option<&LedgerReader>,
    resolve_nested: bool,
) -> Outcome<Dispatch<SlotValue>> {
    let object_type = &parameters.step_info.object_type()?.name;
    if !parameters.request.field_rss_origin_filtering_kill_switch_enabled {
        let field_name = field.field_name();
        for plan in field.child_plans() {
            let (origin_type, origin_field) = &plan.origin_coordinate;
            if field_name != origin_field.as_str() || object_type != origin_type.as_str() {
                let message = format!(
                    "FieldChildPlan with originCoordinate=({origin_type}, {origin_field}) leaked into resolution of \
                     {object_type}.{field_name}"
                );
                return Err(illegal_state(message));
            }
        }
    }

    let environment = DataFetchingEnvironment::new(parameters)?;
    let key = result_key(parameters, field)?;
    let is_parent = is_parent_field(parameters.step_info.field_definition()?);
    let instrumentation = &parameters.constants.instrumentation;
    let observation = if is_parent { None } else { instrumentation.begin_field_execution(parameters)? };
    dispatched(&observation)?;

    let result = parameters.current_object_engine_result.compute_if_absent(&key, |setter| {
        launch_field_child_plans(parameters, field)?;
        let (result, check) = match is_parent {
            true => fetch_parent_field(parameters, field, &environment)?,
            false => fetch_field(parameters, field, &environment, ledger_fetcher(reader, &key)),
        };
        setter.set(RAW_VALUE_SLOT, result.map(|result| Ok(SlotValue::Raw(result)))?)?;
        setter.set(ACCESS_CHECK_SLOT, check)
    })?;

    let nested = {
        let (parameters, field) = (parameters.clone(), field.clone());
        result.clone().then_apply(move |outcome| {
            let outcome = outcome.and_then(raw_result);
            completed(&observation, outcome.as_ref())?;
            match outcome {
                Ok(result) if resolve_nested => {
                    fetch_nested_object(&result, &parameters.step_info.ty.clone(), &field, &parameters)
                }
                _ => Ok(Dispatch::done()),
            }
        })?
    };
    let nested = Dispatch::flatten(nested)?;
    if !parameters.is_shadow_field_execution {
        start_if_requested(parameters, field, &result)?;
    }
    Ok(Dispatch { shallow: result, deep: nested.deep, non_deferred: nested.non_deferred })
}

/// Fetches a field, but nothing below it.
pub(crate) fn resolve_shallow_field(
    parameters: &Arc<ExecutionParameters>,
    field: &Arc<CollectedField>,
) -> Outcome<Value<SlotValue>> {
    Ok(resolve_field(parameters, field, None, false)?.shallow)
}

/// The field result in a raw value slot. A null slot gives an empty result; a checker result is an
/// illegal state.
pub(crate) fn raw_result(slot: SlotValue) -> Outcome<Arc<FieldResolutionResult>> {
    match slot {
        SlotValue::Raw(result) => Ok(result),
        SlotValue::Null => Ok(Arc::default()),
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
    // This one first, because an instrumentation can fail it.
    resolve_field(parameters, field, None, false)?.deep.wait().await?;
    let object = &parameters.current_object_engine_result;
    let type_name = object.object_type().name.as_str();
    let selections = cortenql_graphql::parsed_selections::ParsedSelections {
        type_name: type_name.to_owned(),
        selections: parameters.selection_set.to_ast(parameters.schema().schema()),
        fragments: (*parameters.query_plan.fragments.source).clone(),
    };
    let variables = (*parameters.coerced_variables).clone();
    let selections = parameters.request.selection_set_factory.from_parsed(selections, variables)?;
    let directives = selections.field_directives_of_selection(type_name, field.response_key())?;
    object.fetch_for_resolver(&result_key(parameters, field)?, directives).await
}

/// Starts to fetch what the resolver and the checker of a field require.
///
/// Each required selection set is launched once. The object selections of the resolver go to the
/// current object and its query selections to the query result; other plans go where their parent type
/// says. Plans that belong to another type or field are skipped.
fn launch_field_child_plans(parameters: &Arc<ExecutionParameters>, field: &CollectedField) -> Outcome<()> {
    if field.child_plans().is_empty() {
        return Ok(());
    }
    let object_type = &parameters.current_object_engine_result.object_type().name;
    let field_name = field.field_name();
    let resolver = parameters.request.dispatcher_registry.field_resolver(object_type, field_name);
    let object_selections = resolver.and_then(|resolver| resolver.object_selection_set()).map(|set| set.id());
    let query_selections = resolver.and_then(|resolver| resolver.query_selection_set()).map(|set| set.id());
    // The resolver of a compared field runs, even if what it requires is normally not executed.
    let is_compared = parameters.is_shadow_field_execution
        && matches!(&parameters.origin, ExecutionOrigin::Field(owner) if !owner.is_shadow_field_execution);
    let mut seen: Vec<RequiredSelectionSetId> = Vec::new();
    for child in field.child_plans() {
        // A field of an abstract type can have plans for other types. Their variables may need an
        // object of that type.
        let (origin_type, origin_field) = &child.origin_coordinate;
        let is_own = object_type == origin_type.as_str() && field_name == origin_field.as_str();
        let id = child.required_selection_set_id;
        if !is_own || seen.contains(&id) {
            continue;
        }
        let plan = find_required_plan(id, parameters)?;
        let target = if Some(id) == object_selections {
            ChildQueryPlanTarget::CurrentObjectResult
        } else if Some(id) == query_selections {
            ChildQueryPlanTarget::CurrentQueryResult
        } else {
            parameters.target_for_child_plan(&plan)?
        };
        let is_for_resolver = Some(id) == object_selections || Some(id) == query_selections;
        if is_compared && is_for_resolver {
            launch_unconditionally(parameters, &plan, None, target, &seen)?;
        } else {
            launch_query_plan(parameters, &plan, None, target, &seen)?;
        }
        seen.push(id);
    }
    Ok(())
}

/// Executes a plan in the background, after the plans that it depends on.
///
/// Does nothing if the plan is in `seen` or if its execution condition says no. `condition_environment`
/// is what that condition is asked with. A failure of the plan is only logged.
pub fn launch_query_plan(
    parameters: &Arc<ExecutionParameters>,
    plan: &Arc<QueryPlan>,
    condition_environment: Option<&dyn CortenQLDataFetchingEnvironment>,
    target: ChildQueryPlanTarget,
    seen: &[RequiredSelectionSetId],
) -> Outcome<()> {
    let is_seen = plan.required_selection_set_id.is_some_and(|id| seen.contains(&id));
    if is_seen || !plan.execution_condition.should_execute(condition_environment) {
        return Ok(());
    }
    launch_unconditionally(parameters, plan, condition_environment, target, seen)
}

/// Like `launch_query_plan`, without the check of the plan's own condition. The plans that this one
/// depends on are still launched conditionally. The variables of the plan are resolved in the
/// background before its fields are fetched.
fn launch_unconditionally(
    parameters: &Arc<ExecutionParameters>,
    plan: &Arc<QueryPlan>,
    condition_environment: Option<&dyn CortenQLDataFetchingEnvironment>,
    target: ChildQueryPlanTarget,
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
            _ => parameters.target_for_child_plan(&child)?,
        };
        launch_query_plan(parameters, &child, condition_environment, child_target, seen)?;
        seen_here.push(child_id);
    }

    let (parameters, plan) = (parameters.clone(), plan.clone());
    parameters.scope().clone().launch(async move {
        let (current_result, query_result) = parameters.child_plan_variable_results(&plan, &target)?;
        let source = VariableSource {
            context: parameters.engine_execution_context(),
            arguments: parameters.step_info.arguments()?,
            current_result,
            query_result,
            instrumentation: None,
        };
        let variables = source.resolve(&plan).await?;
        let child = parameters.for_child_plan(&plan, variables, target)?;
        let mode = mode_for(&child, child.current_object_engine_result.object_type());
        fetch_object(&child, mode)?;
        Ok(())
    });
    Ok(())
}

/// Prepares to fetch the fields of a plan that were materialized for the current object.
///
/// Gives a function that launches the plan on the current object, or `None` if `shape` is empty or the
/// condition of the plan says no. Fails if the object has no ledger to read from.
pub(crate) fn prepare_plan_launch(
    parameters: &Arc<ExecutionParameters>,
    plan: &Arc<QueryPlan>,
    shape: &KeyTree,
) -> Outcome<Option<Box<dyn FnOnce() + Send + Sync>>> {
    if shape.is_empty() {
        return Ok(None);
    }
    let source = parameters.current_object_engine_result.mat_source();
    if !matches!(source.map(|source| &**source), Some(MatSource::Ledger(_))) {
        return Err(illegal_state("Required value was null."));
    }
    if !plan.execution_condition.should_execute(None) {
        return Ok(None);
    }
    let (parameters, plan) = (parameters.clone(), plan.clone());
    Ok(Some(Box::new(move || {
        parameters.scope().clone().launch(async move {
            let variables = parameters.coerced_variables.clone();
            let child = parameters.for_child_plan(&plan, variables, ChildQueryPlanTarget::CurrentObjectResult)?;
            let mode = mode_for(&child, child.current_object_engine_result.object_type());
            fetch_object(&child, mode)?;
            Ok(())
        });
    })))
}

/// Gives the result and the access check. A failure of the engine is in both.
fn fetch_field(
    parameters: &Arc<ExecutionParameters>,
    field: &Arc<CollectedField>,
    environment: &Arc<DataFetchingEnvironment>,
    ledger: Option<LedgerDataFetcher>,
) -> (FieldResult, CheckValue) {
    try_fetch_field(parameters, field, environment, ledger).unwrap_or_else(|failure| {
        let location = field_location(parameters, field);
        let failure = InternalEngineException::wrap(failure, parameters.path().clone(), location);
        (Value::Failed(failure.clone()), Value::Failed(failure))
    })
}

/// Reads the field from a materialization, if it is in one. Fields with a resolver are not.
fn ledger_fetcher(reader: Option<&LedgerReader>, key: &Key) -> Option<LedgerDataFetcher> {
    let reader = reader.filter(|reader| !key.name().starts_with("__") && reader.can_fetch(key))?;
    Some(LedgerDataFetcher { reader: reader.clone(), key: key.clone() })
}

/// Starts the access check and the data fetcher of a field, and builds the result of the fetched value.
///
/// The returned check combines the check of the field with that of the type it resolved to. Fields of
/// mutations and subscriptions only run their data fetcher after the field check passed.
fn try_fetch_field(
    parameters: &Arc<ExecutionParameters>,
    field: &Arc<CollectedField>,
    environment: &Arc<DataFetchingEnvironment>,
    ledger: Option<LedgerDataFetcher>,
) -> Outcome<(FieldResult, CheckValue)> {
    let field_check = field_check(parameters, environment)?;
    // A mutation must not run without access. Other fields are fetched while the check runs.
    let is_gated = is_mutation_or_subscription_field(parameters)?;
    let gate = is_gated.then(|| field_check.clone());
    let fetcher = match ledger {
        Some(ledger) => Arc::new(ledger),
        None => data_fetcher_for(parameters, field.field_name()),
    };
    let RawFetch { fetched, raw, observation } = fetch_raw_value(parameters, field, environment, fetcher, gate)?;

    let field_type = parameters.step_info.unwrapped_non_null_type();
    let result = resolution_result(parameters, field, &field_type, fetched)?;
    let check = combine_with_type_check(parameters, environment, field_check.clone(), &field_type, result.clone())?;
    if observation.is_some() {
        observe_fetching(observation, raw, check.clone(), is_gated.then_some(field_check));
    }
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

/// What `fetch_raw_value` gives.
struct RawFetch {
    /// The value with its local context, or the failure wrapped in a `FieldFetchingException`.
    fetched: Value<FetchedValue>,
    /// The value as the data fetcher returned it.
    raw: Value<EngineValue>,
    /// The `begin_field_fetching` observation, which the caller has to complete.
    observation: Observation<EngineValue>,
}

/// Runs the resolver of a field again. Gives its value before and after the engine looked at it.
pub(crate) fn fetch_again(
    parameters: &Arc<ExecutionParameters>,
    field: &Arc<CollectedField>,
) -> Outcome<(Value<EngineValue>, Value<FetchedValue>)> {
    let environment = DataFetchingEnvironment::new(parameters)?;
    let fetcher = data_fetcher_for(parameters, field.field_name());
    let RawFetch { fetched, raw, observation } = fetch_raw_value(parameters, field, &environment, fetcher, None)?;
    if observation.is_some() {
        observe_fetching(observation, raw.clone(), Value::Sync(SlotValue::Null), None);
    }
    Ok((raw, fetched))
}

/// Runs the data fetcher. With a gate, only if that check succeeds, and otherwise gives null.
fn fetch_raw_value(
    parameters: &Arc<ExecutionParameters>,
    field: &Arc<CollectedField>,
    environment: &Arc<DataFetchingEnvironment>,
    fetcher: Arc<dyn DataFetcher>,
    gate: Option<CheckValue>,
) -> Outcome<RawFetch> {
    let instrumentation = &parameters.constants.instrumentation;
    let observation = instrumentation.begin_field_fetching(environment)?;
    dispatched(&observation)?;
    let fetcher = instrumentation.instrument_data_fetcher(fetcher, environment)?;
    let fetch = {
        let environment = environment.clone();
        move || fetcher.get(&environment).unwrap_or_else(Value::Failed)
    };
    let raw = match gate {
        None => fetch(),
        Some(check) => check.then_compose(move |check| match check {
            Ok(SlotValue::Checker(CheckerResult::Error(_))) | Err(_) => Ok(Value::Sync(EngineValue::Null)),
            Ok(_) => Ok(fetch()),
        })?,
    };
    let fetched = raw.clone().then_compose(to_fetched(parameters, field))?;
    Ok(RawFetch { fetched, raw, observation })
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
            Ok(value) => Value::Sync(to_fetched_value(&parameters, value)),
            Err(failure) => {
                let location = field_location(&parameters, &field);
                Value::Failed(FieldFetchingException::wrap(failure, parameters.path().clone(), location))
            }
        })
    }
}

/// Completes the observation once. A failure of the data fetcher comes before one of a check, but a
/// field check that prevented the data fetcher comes first.
fn observe_fetching(
    observation: Observation<EngineValue>,
    raw: Value<EngineValue>,
    check: CheckValue,
    gate: Option<CheckValue>,
) {
    let check_failure = |outcome: Outcome<SlotValue>| match outcome {
        Ok(SlotValue::Checker(CheckerResult::Error(error))) => Some(error.error()),
        Ok(_) => None,
        Err(failure) => Some(failure),
    };
    let complete = |observation: &Observation<EngineValue>, result: Result<&EngineValue, &Throwable>| {
        if let Err(failure) = completed(observation, result) {
            log_observer_failure(&failure);
        }
    };
    let observe_fetch = move |observation: Observation<EngineValue>| {
        raw.on_completion(move |value| match value {
            Err(failure) => complete(&observation, Err(&failure)),
            Ok(value) => check.on_completion(move |check| match check_failure(check) {
                Some(failure) => complete(&observation, Err(&failure)),
                None => complete(&observation, Ok(&value)),
            }),
        });
    };
    match gate {
        None => observe_fetch(observation),
        Some(gate) => gate.on_completion(move |gate| match check_failure(gate) {
            Some(failure) => complete(&observation, Err(&failure)),
            None => observe_fetch(observation),
        }),
    }
}
/// The field is fetched by now, so the failure of an instrumentation can only be logged.
fn log_observer_failure(failure: &Throwable) {
    struct FieldResolver;
    crate::logging::logger::<FieldResolver>()
        .error(format!("An instrumentation failed after a field was fetched: {failure}"));
}

/// A `@parent` field is the object that contains the current one.
///
/// No data fetcher runs: the value refers to the parameters of that object, or is null at the root.
/// The access check of the field still runs. Not possible in a shadow execution.
fn fetch_parent_field(
    parameters: &Arc<ExecutionParameters>,
    field: &Arc<CollectedField>,
    environment: &Arc<DataFetchingEnvironment>,
) -> Outcome<(FieldResult, CheckValue)> {
    if parameters.is_shadow_field_execution {
        let failure = illegal_state("@parent fields are not supported during shadow field execution");
        return Ok((Value::Failed(failure.clone()), Value::Failed(failure)));
    }
    let check = field_check(parameters, environment)?;
    let value = match parameters.nearest_object_ancestor()? {
        None => EngineValue::Null,
        Some(ancestor) => {
            let local_context = Some(ancestor.local_context.clone());
            let data = EngineValue::Opaque(Arc::new(ParentFieldValue { parameters: ancestor }));
            DataFetcherResult { data, local_context, ..DataFetcherResult::default() }.into()
        }
    };
    let field_type = parameters.step_info.unwrapped_non_null_type();
    let fetched = Value::Sync(to_fetched_value(parameters, value));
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
            let location = field_location(&parameters, &field);
            InternalEngineException::wrap_unless_located(failure, parameters.path(), location)
        }
    };
    let builder = ResultBuilder { parameters: parameters.clone() };
    let field_type = field_type.clone();
    let policy = parameters.resolution_policy;
    fetched
        .flat_map(move |fetched| builder.build(&field_type, fetched, policy, &[]))?
        .recover(move |failure| Ok(Value::Failed(locate(failure))))
}

/// Makes an engine result of a fetched value.
struct ResultBuilder {
    /// The parameters of the field that was fetched.
    parameters: Arc<ExecutionParameters>,
}
impl ResultBuilder {
    /// Builds the result for a value of type `ty`. `indices` tell where the value is, if it is in a list.
    /// A value that names its own resolution policy replaces `policy` for itself and what is below it.
    fn build(
        &self,
        ty: &Type,
        fetched: FetchedValue,
        policy: ResolutionPolicy,
        indices: &[usize],
    ) -> Outcome<FieldResult> {
        let (value, policy) = unwrap_resolution_value(&fetched.value, policy);
        let value = value.clone();
        self.engine_result(ty, &value, &fetched, policy, indices)?.map(move |engine_result| {
            let fetched = FetchedValue { value, ..fetched };
            Ok(Arc::new(FieldResolutionResult::from_fetched_value(engine_result, fetched, policy)))
        })
    }

    /// Chooses the kind of result by the type and the value: null, a leaf, a list of cells or an object.
    ///
    /// Fails if a list type has a value that is not a list, if the value of an abstract type is not an
    /// object, or if that object's type is not a possible type of the abstract type.
    fn engine_result(
        &self,
        ty: &Type,
        value: &EngineValue,
        fetched: &FetchedValue,
        policy: ResolutionPolicy,
        indices: &[usize],
    ) -> Outcome<Value<EngineResult>> {
        if value.is_null() {
            return Ok(Value::Sync(EngineResult::Null));
        }
        if let Some(parent) = ParentFieldValue::of(value) {
            let object = parent.parameters.current_object_engine_result.clone();
            return Ok(Value::Sync(EngineResult::Object(object)));
        }
        let name = match ty {
            Type::Named(name) | Type::NonNullNamed(name) => name,
            Type::List(item_type) | Type::NonNullList(item_type) => {
                let EngineValue::List(items) = value else {
                    return Err(illegal_state(format!("Expected data to be an Iterable, was {}.", kind_of(value))));
                };
                let cells = items.iter().enumerate().map(|(index, item)| {
                    let indices: Vec<_> = indices.iter().copied().chain([index]).collect();
                    self.item(item_type, item, policy, &indices)
                });
                return Ok(Value::Sync(EngineResult::List(cells.collect::<Outcome<_>>()?)));
            }
        };
        let schema = self.parameters.schema().schema();
        let object_type = match schema.types.get(name) {
            Some(ExtendedType::Scalar(_) | ExtendedType::Enum(_)) => {
                return Ok(Value::Sync(EngineResult::Leaf(value.clone())))
            }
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
                    let message = format!("Runtime Object type '{object_name}' is not a possible type for '{name}'.");
                    UnresolvedTypeException(message)
                })?
            }
            _ => return Err(illegal_state("ObjectEngineResult must wrap a GraphQLObjectType.")),
        };
        self.object(object_type, value, fetched, policy, indices)?.map(|object| Ok(EngineResult::Object(object)))
    }

    /// The result store for an object value.
    ///
    /// A reference that still has to be resolved gives a pending store. A node with a selective
    /// resolver is resolved for the selected fields first. Other objects get a source to fetch missing
    /// fields from, if the resolver of the field can be run again for more fields, or if the object
    /// came with a parent that has such a source.
    fn object(
        &self,
        object_type: GraphQLObjectType,
        value: &EngineValue,
        fetched: &FetchedValue,
        policy: ResolutionPolicy,
        indices: &[usize],
    ) -> Outcome<Value<ObjectEngineResult>> {
        let parameters = &self.parameters;
        let field = parameters.field()?;
        let data = as_object_data(value);
        let mat_source = match data.as_ref().and_then(LazyEngineObjectData::of) {
            Some(LazyEngineObjectData::Node(node)) if is_node_mat_backed(parameters, &object_type.name) => {
                return Ok(resolve_selective_node(parameters, object_type, node, value, fetched, policy));
            }
            Some(lazy) => return Ok(Value::Sync(resolve_lazy_object(parameters, object_type, lazy))),
            None => match &data {
                Some(data) if !parameters.request.mat.field_value_reader.supports_materialization(&**data) => None,
                Some(data) if is_field_mat_backed(parameters, field)? => {
                    let supplied: Option<SuppliedFields> = match &fetched.value {
                        EngineValue::ParentSupplied(supplied) => {
                            let supplied = supplied.clone();
                            Some(Arc::new(move |object_type, name| supplied.is_supplied(object_type, name)))
                        }
                        _ => None,
                    };
                    let source = FieldMat::source_for(parameters, data, policy, indices.to_vec(), supplied)?;
                    Some(Arc::new(source))
                }
                _ => embedded_mat_source(parameters, field, &object_type, indices, policy)?,
            },
        };
        let result = ObjectEngineResult::new(object_type, mat_source);
        parameters.request.add_result(&result);
        Ok(Value::Sync(result))
    }

    /// The cell of a list item, with its result and the access check of its type.
    /// The access check only starts when the item is known.
    fn item(
        &self,
        item_type: &Type,
        item: &EngineValue,
        policy: ResolutionPolicy,
        indices: &[usize],
    ) -> Outcome<FieldCell> {
        let fetched = to_fetched_value(&self.parameters, item.clone());
        new_cell_with(|setter| {
            let result = self.build(item_type, fetched, policy, indices)?;
            setter.set(RAW_VALUE_SLOT, result.clone().map(|result| Ok(SlotValue::Raw(result)))?)?;
            let parameters = self.parameters.clone();
            let index = indices.last().copied().unwrap_or_default();
            let check = result.then_compose(move |result| {
                let Ok(result) = result else { return Ok(Value::Sync(SlotValue::Null)) };
                let EngineResult::Object(object) = &result.engine_result else {
                    return Ok(Value::Sync(SlotValue::Null));
                };
                let registry = &parameters.request.dispatcher_registry;
                if registry.type_checker(&object.object_type().name).is_none() {
                    return Ok(Value::Sync(SlotValue::Null));
                }
                let parameters = parameters.for_list_item(index)?;
                let environment = DataFetchingEnvironment::new(&parameters)?;
                type_check(&parameters, &environment, object, &result)
            })?;
            setter.set(ACCESS_CHECK_SLOT, check)
        })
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
        EngineValue::ParentManaged(_) => "a ParentManagedValue",
        EngineValue::StandardResolution(_) => "a StandardResolutionValue",
        EngineValue::ParentSupplied(_) => "a ParentSuppliedValue",
        EngineValue::Opaque(_) => "an opaque value",
    }
}

/// The result can be used at once. It is completed in the background.
fn resolve_lazy_object(
    parameters: &Arc<ExecutionParameters>,
    object_type: GraphQLObjectType,
    lazy: LazyEngineObjectData,
) -> ObjectEngineResult {
    let result = ObjectEngineResult::new_pending(object_type.clone(), None);
    parameters.request.add_result(&result);
    let (parameters, pending) = (parameters.clone(), result.clone());
    parameters.scope().clone().launch(async move {
        match resolve_lazy_data(&parameters, &object_type, &lazy).await {
            Ok(Some(_)) => pending.resolve_to_value(),
            Ok(None) => pending.resolve_to_null(),
            Err(failure) => pending.resolve_exceptionally(failure),
        }
    });
    result
}

/// A node whose resolver is called for the fields that are asked for. The result can be used when the
/// first of them are there. If that fails, the result has the failure.
fn resolve_selective_node(
    parameters: &Arc<ExecutionParameters>,
    object_type: GraphQLObjectType,
    node: Arc<NodeEngineObjectDataImpl>,
    value: &EngineValue,
    fetched: &FetchedValue,
    policy: ResolutionPolicy,
) -> Value<ObjectEngineResult> {
    let (source, ledger) = NodeMat::source_for(parameters, &node);
    let result = ObjectEngineResult::new_pending(object_type.clone(), Some(Arc::new(source)));
    parameters.request.add_result(&result);
    let (parameters, value, context) = (parameters.clone(), value.clone(), fetched.local_context.clone());
    Value::from_deferred(parameters.scope().clone().start_deferred(async move {
        let resolve = async {
            let field = parameters.field()?;
            let traversal = parameters.for_object_traversal(field, &result, &context, &value, policy)?;
            let shape = selected_key_tree(&traversal)?.filter(&node_initial_resolution_filter);
            let shape = shape.without_empty_type_branches();
            if shape.is_empty() {
                // Others may read from the reference itself, and wait until it is resolved.
                resolve_lazy_data(&parameters, &object_type, &LazyEngineObjectData::Node(node)).await?;
            } else {
                let handle: Arc<dyn ExecutionHandle> = traversal;
                ledger.materialize_initial(&shape, &handle).await?;
            }
            Outcome::Ok(())
        };
        match resolve.await {
            Ok(()) => result.resolve_to_value()?,
            Err(failure) => {
                result.resolve_exceptionally(failure.clone())?;
                if failure.is_cancellation() {
                    return Err(failure);
                }
            }
        }
        Ok(result)
    }))
}

/// Resolves a reference with the selections on the current field, observed as a node fetch.
/// Gives `None` if the object turns out to be null.
async fn resolve_lazy_data(
    parameters: &Arc<ExecutionParameters>,
    object_type: &GraphQLObjectType,
    lazy: &LazyEngineObjectData,
) -> Outcome<Option<Arc<dyn EngineObjectData>>> {
    let context = parameters.engine_execution_context();
    let resolve = async {
        let selections = engine_selection_set(parameters, &context)?;
        let selections = selections.ok_or_else(|| illegal_state("Expected selections for an object"))?;
        lazy.resolve_data(&selections, &context).await
    };
    with_node_observation(parameters, &object_type.name, resolve).await
}

/// Lets the instrumentation observe how an object of this type is resolved. Gives the outcome of
/// `resolve`, or the failure of the instrumentation.
pub(crate) async fn with_node_observation<T>(
    parameters: &ExecutionParameters,
    type_name: &str,
    resolve: impl Future<Output = Outcome<T>>,
) -> Outcome<T> {
    let resolver = parameters.request.dispatcher_registry.node_resolver(type_name);
    let observation = parameters.constants.instrumentation.begin_node_fetching(&NodeFetchingParameters {
        required_by: parameters.query_plan.attribution.clone(),
        resolver_metadata: resolver.map(|resolver| resolver.resolver_metadata().clone()),
    })?;
    dispatched(&observation)?;
    let data = resolve.await;
    completed(&observation, data.as_ref().map(|_| &()))?;
    data
}

/// Fetches the fields of the object, or of the objects in the list, that a field resolved to.
///
/// The items of a list are started in a task of their own. The failure of an item does not fail the
/// dispatch. Leaves and nulls have nothing below them.
fn fetch_nested_object(
    result: &FieldResolutionResult,
    ty: &Type,
    field: &Arc<CollectedField>,
    parameters: &Arc<ExecutionParameters>,
) -> Outcome<Dispatch<()>> {
    match (&result.engine_result, ty) {
        (EngineResult::List(cells), Type::List(item_type) | Type::NonNullList(item_type)) => {
            let schema = parameters.schema().schema();
            let definition = schema.types.get(item_type.inner_named_type());
            if matches!(definition, Some(ExtendedType::Scalar(_) | ExtendedType::Enum(_))) {
                // The items of a leaf list are complete already.
                return Ok(Dispatch::done());
            }
            let (cells, item_type) = (cells.clone(), (**item_type).clone());
            let (field, parameters) = (field.clone(), parameters.clone());
            // On its own, so that the fields next to a long list do not have to wait for it.
            let items = parameters.scope().clone().start_deferred(async move {
                let mut dispatches = Vec::with_capacity(cells.len());
                for (index, cell) in cells.iter().enumerate() {
                    let item_parameters = parameters.for_list_item(index)?;
                    let (item_type, field) = (item_type.clone(), field.clone());
                    let item = cell.get_value(RAW_VALUE_SLOT)?.map(move |raw| {
                        fetch_nested_object(&*raw_result(raw)?, &item_type, &field, &item_parameters)
                    })?;
                    // The failure of an item is reported when it is completed.
                    let item = Dispatch::flatten(item.recover(|_| Ok(Value::Sync(Dispatch::done())))?)?;
                    dispatches.push(Dispatch {
                        shallow: item.shallow.recover(|_| Ok(Value::Sync(())))?,
                        deep: item.deep.recover(|_| Ok(Value::Sync(())))?,
                        non_deferred: item.non_deferred.recover(|_| Ok(Value::Sync(())))?,
                    });
                }
                Ok(wait_for_all(&dispatches))
            });
            Dispatch::flatten(Value::from_deferred(items))
        }
        (EngineResult::Object(object), _) => {
            let (context, policy) = (&result.local_context, result.resolution_policy);
            let source = &result.original_source;
            let object_parameters = if is_parent_field(parameters.step_info.field_definition()?) {
                let parent = ParentFieldValue::of(source)
                    .ok_or_else(|| illegal_state(format!("Expected ParentFieldValue but got {}", kind_of(source))))?;
                parameters.for_parent_field_traversal(field, &parent.parameters, context, policy)?
            } else {
                parameters.for_object_traversal(field, object, context, source, policy)?
            };
            let mode = mode_for(parameters, object.object_type());
            if !needs_new_stack(parameters) {
                return dispatch_object(&object_parameters, mode);
            }
            let dispatch = async move { dispatch_object(&object_parameters, mode) };
            Dispatch::flatten(Value::from_deferred(parameters.scope().start_on_new_stack(dispatch)))
        }
        (EngineResult::List(_), _) => Err(illegal_state("Expected iterable engineResult only for a list type")),
        (EngineResult::Null | EngineResult::Leaf(_), _) => Ok(Dispatch::done()),
    }
}
