//! Fetches the fields of objects and stores the results. `field_completer` makes the response of them.
use std::collections::VecDeque;
use std::sync::Arc;

use apollo_compiler::ast::Type;
use apollo_compiler::schema::ExtendedType;
use vd_engine_api::checker_result::CheckerResult;
use vd_engine_api::engine_object_data::{EngineObjectData, GraphQLObjectType};
use vd_engine_api::engine_value::EngineValue;
use vd_engine_api::required_selection_set::RequiredSelectionSetId;
use vd_engine_api::resolution_policy::ResolutionPolicy;
use vd_engine_api::viaduct_data_fetching_environment::ViaductDataFetchingEnvironment;
use vd_shared_deferred::deferred::Outcome;
use vd_shared_errors::throwable::Throwable;
use vd_shared_graphql::graph_ql_oss_extensions::is_parent_field;

use crate::access_check_runner::{combine_with_type_check, field_check, type_check, CheckValue};
use crate::collect_fields::CollectedField;
use crate::data_fetcher::{data_fetcher_for, field_location, DataFetcherResult, DataFetchingEnvironment};
use crate::exceptions::{FieldFetchingException, InternalEngineException, UnresolvedTypeException};
use crate::execution_parameters::{ChildQueryPlanTarget, ExecutionParameters, ParentFieldValue};
use crate::field_execution_helpers::{
    collect_fields, engine_selection_set, find_required_plan, illegal_state, result_key, to_fetched_value,
    unwrap_resolution_value, VariableSource,
};
use crate::field_resolution_result::{EngineResult, FetchedValue, FieldResolutionResult};
use crate::instrumentation::{completed, dispatched, NodeFetchingParameters, Observation};
use crate::lazy_engine_object_data::{as_object_data, LazyEngineObjectData};
use crate::object_engine_result::{
    new_cell_with, FieldCell, ObjectEngineResult, SlotValue, ACCESS_CHECK_SLOT, RAW_VALUE_SLOT,
};
use crate::query_plan::QueryPlan;
use crate::value::Value;

/// Whether the fields of an object wait for each other. Mutations do.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExecutionMode {
    Normal,
    Serial,
}

type FieldResult = Value<Arc<FieldResolutionResult>>;

/// What fetching something gives, at different points in time.
#[derive(Clone)]
struct Dispatch<T> {
    /// The thing itself.
    shallow: Value<T>,
    /// Also everything below it.
    deep: Value<()>,
}
impl Dispatch<()> {
    fn done() -> Self {
        Self { shallow: Value::Sync(()), deep: Value::Sync(()) }
    }
    fn flatten(dispatch: Value<Self>) -> Outcome<Self> {
        Ok(Self {
            shallow: dispatch.clone().flat_map(|dispatch| Ok(dispatch.shallow))?,
            deep: dispatch.flat_map(|dispatch| Ok(dispatch.deep))?,
        })
    }
}

/// Fetches the selected fields of the current object, and everything below them.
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

fn dispatch_object(parameters: &Arc<ExecutionParameters>, mode: ExecutionMode) -> Outcome<Dispatch<()>> {
    let observation = parameters.constants.instrumentation.begin_fetch_object(parameters)?;
    dispatched(&observation)?;
    let dispatch = dispatch_fields(parameters, mode).and_then(|dispatch| {
        let object = parameters.current_object_engine_result.clone();
        dispatch.shallow.clone().on_completion(move |_| {
            object.field_resolution_state().complete(());
        });
        Ok(dispatch)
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

fn dispatch_fields(parameters: &Arc<ExecutionParameters>, mode: ExecutionMode) -> Outcome<Dispatch<()>> {
    let object_type = parameters.current_object_engine_result.object_type().clone();
    let collected = collect_fields(&object_type, parameters)?;
    if mode == ExecutionMode::Serial {
        let fields = collected.fields.values().cloned().collect();
        return dispatch_serially(parameters.clone(), object_type, fields, Vec::new());
    }
    let mut dispatches = Vec::with_capacity(collected.fields.len());
    for field in collected.fields.values() {
        dispatches.push(resolve_field(&parameters.for_field(&object_type, field)?, field, true)?);
    }
    Ok(wait_for_all(&dispatches))
}

fn wait_for_all<T: Clone + Send + Sync + 'static>(dispatches: &[Dispatch<T>]) -> Dispatch<()> {
    let shallow: Vec<_> = dispatches.iter().map(|dispatch| dispatch.shallow.clone()).collect();
    let deep: Vec<_> = dispatches.iter().map(|dispatch| dispatch.deep.clone()).collect();
    Dispatch { shallow: Value::wait_all(&shallow), deep: Value::wait_all(&deep) }
}

/// Each field starts when the one before it is done, with everything below it. If one fails, the
/// fields after it are not executed.
fn dispatch_serially(
    parameters: Arc<ExecutionParameters>,
    object_type: GraphQLObjectType,
    fields: VecDeque<Arc<CollectedField>>,
    dispatches: Vec<Dispatch<SlotValue>>,
) -> Outcome<Dispatch<()>> {
    let all = serial_step(parameters, object_type, fields, dispatches)?;
    Dispatch::flatten(all)
}
fn serial_step(
    parameters: Arc<ExecutionParameters>,
    object_type: GraphQLObjectType,
    mut fields: VecDeque<Arc<CollectedField>>,
    mut dispatches: Vec<Dispatch<SlotValue>>,
) -> Outcome<Value<Dispatch<()>>> {
    while let Some(field) = fields.pop_front() {
        let dispatch = resolve_field(&parameters.for_field(&object_type, &field)?, &field, true)?;
        let deep = dispatch.deep.clone();
        dispatches.push(dispatch);
        match deep {
            Value::Sync(()) => {}
            Value::Failed(failure) => return Ok(Value::Failed(failure)),
            pending => return pending.flat_map(move |()| serial_step(parameters, object_type, fields, dispatches)),
        }
    }
    Ok(Value::Sync(wait_for_all(&dispatches)))
}

/// Fetches a field, unless that was done before. The parameters are those of the field.
fn resolve_field(
    parameters: &Arc<ExecutionParameters>,
    field: &Arc<CollectedField>,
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
            false => fetch_field(parameters, field, &environment),
        };
        setter.set(RAW_VALUE_SLOT, result.map(|result| Ok(SlotValue::Raw(result)))?)?;
        setter.set(ACCESS_CHECK_SLOT, check)
    })?;

    let (parameters, field) = (parameters.clone(), field.clone());
    let nested = result.clone().then_apply(move |outcome| {
        let outcome = outcome.and_then(raw_result);
        completed(&observation, outcome.as_ref())?;
        match outcome {
            Ok(result) if resolve_nested => {
                fetch_nested_object(&result, &parameters.step_info.ty.clone(), &field, &parameters)
            }
            _ => Ok(Dispatch::done()),
        }
    })?;
    Ok(Dispatch { shallow: result, deep: nested.flat_map(|nested| Ok(nested.deep))? })
}

pub(crate) fn raw_result(slot: SlotValue) -> Outcome<Arc<FieldResolutionResult>> {
    match slot {
        SlotValue::Raw(result) => Ok(result),
        SlotValue::Null => Ok(Arc::default()),
        SlotValue::Checker(_) => Err(illegal_state("Expected raw slot to contain a FieldResolutionResult")),
    }
}

/// Resolves a field for a resolver that refers to it, but nothing below it.
pub async fn resolve_shallow_field_result(
    parameters: &Arc<ExecutionParameters>,
    field: &Arc<CollectedField>,
) -> Outcome<Arc<FieldResolutionResult>> {
    // This one first, because an instrumentation can fail it.
    resolve_field(parameters, field, false)?.deep.wait().await?;
    let object = &parameters.current_object_engine_result;
    let type_name = object.object_type().name.as_str();
    let selections = vd_shared_graphql::parsed_selections::ParsedSelections {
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
fn launch_field_child_plans(parameters: &Arc<ExecutionParameters>, field: &CollectedField) -> Outcome<()> {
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
        launch_query_plan(parameters, &plan, None, target, &seen)?;
        seen.push(id);
    }
    Ok(())
}

/// Executes a plan in the background, after the plans that it depends on.
pub fn launch_query_plan(
    parameters: &Arc<ExecutionParameters>,
    plan: &Arc<QueryPlan>,
    condition_environment: Option<&dyn ViaductDataFetchingEnvironment>,
    target: ChildQueryPlanTarget,
    seen: &[RequiredSelectionSetId],
) -> Outcome<()> {
    let own_id = plan.required_selection_set_id;
    if own_id.is_some_and(|id| seen.contains(&id)) || !plan.execution_condition.should_execute(condition_environment) {
        return Ok(());
    }
    let mut seen_here: Vec<_> = seen.iter().copied().chain(own_id).collect();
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

/// Gives the result and the access check. A failure of the engine is in both.
fn fetch_field(
    parameters: &Arc<ExecutionParameters>,
    field: &Arc<CollectedField>,
    environment: &Arc<DataFetchingEnvironment>,
) -> (FieldResult, CheckValue) {
    try_fetch_field(parameters, field, environment).unwrap_or_else(|failure| {
        let location = field_location(parameters, field);
        let failure = InternalEngineException::wrap(failure, parameters.path().clone(), location);
        (Value::Failed(failure.clone()), Value::Failed(failure))
    })
}

fn try_fetch_field(
    parameters: &Arc<ExecutionParameters>,
    field: &Arc<CollectedField>,
    environment: &Arc<DataFetchingEnvironment>,
) -> Outcome<(FieldResult, CheckValue)> {
    let field_check = field_check(parameters, environment)?;
    // A mutation must not run without access. Other fields are fetched while the check runs.
    let is_gated = is_mutation_or_subscription_field(parameters)?;
    let gate = is_gated.then(|| field_check.clone());
    let RawFetch { fetched, raw, observation } = fetch_raw_value(parameters, field, environment, gate)?;

    let field_type = parameters.step_info.unwrapped_non_null_type();
    let result = resolution_result(parameters, field, &field_type, fetched)?;
    let check =
        combine_with_type_check(parameters, environment, field_check.clone(), &field_type, result.clone())?;
    if observation.is_some() {
        observe_fetching(observation, raw, check.clone(), is_gated.then_some(field_check));
    }
    Ok((result, check))
}

fn is_mutation_or_subscription_field(parameters: &ExecutionParameters) -> Outcome<bool> {
    let object_type = parameters.step_info.object_type()?;
    let roots = &parameters.schema().schema().schema_definition;
    let is_root = [&roots.mutation, &roots.subscription]
        .into_iter()
        .any(|root| root.as_ref().is_some_and(|root| root.name == object_type.name));
    Ok(is_root || mode_for(parameters, object_type) == ExecutionMode::Serial)
}

struct RawFetch {
    fetched: Value<FetchedValue>,
    raw: Value<EngineValue>,
    observation: Observation<EngineValue>,
}

/// Runs the data fetcher. With a gate, only if that check succeeds, and otherwise gives null.
fn fetch_raw_value(
    parameters: &Arc<ExecutionParameters>,
    field: &Arc<CollectedField>,
    environment: &Arc<DataFetchingEnvironment>,
    gate: Option<CheckValue>,
) -> Outcome<RawFetch> {
    let instrumentation = &parameters.constants.instrumentation;
    let observation = instrumentation.begin_field_fetching(environment)?;
    dispatched(&observation)?;
    let fetcher = data_fetcher_for(parameters, field.field_name());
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
fn log_observer_failure(failure: &Throwable) {
    struct FieldResolver;
    vd_shared_utils::logger_property::logger::<FieldResolver>()
        .error(format!("An instrumentation failed after a field was fetched: {failure}"));
}

/// A `@parent` field is the object that contains the current one.
fn fetch_parent_field(
    parameters: &Arc<ExecutionParameters>,
    field: &Arc<CollectedField>,
    environment: &Arc<DataFetchingEnvironment>,
) -> Outcome<(FieldResult, CheckValue)> {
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
        .flat_map(move |fetched| Ok(Value::from_outcome(builder.build(&field_type, fetched, policy).map(Arc::new))))?
        .recover(move |failure| Ok(Value::Failed(locate(failure))))
}

/// Makes an engine result of a fetched value.
struct ResultBuilder {
    parameters: Arc<ExecutionParameters>,
}
impl ResultBuilder {
    fn build(&self, ty: &Type, fetched: FetchedValue, policy: ResolutionPolicy) -> Outcome<FieldResolutionResult> {
        let (value, policy) = unwrap_resolution_value(&fetched.value, policy);
        let value = value.clone();
        let engine_result = self.engine_result(ty, &value, policy)?;
        Ok(FieldResolutionResult::from_fetched_value(engine_result, FetchedValue { value, ..fetched }, policy))
    }

    fn engine_result(&self, ty: &Type, value: &EngineValue, policy: ResolutionPolicy) -> Outcome<EngineResult> {
        if value.is_null() {
            return Ok(EngineResult::Null);
        }
        if let Some(parent) = ParentFieldValue::of(value) {
            return Ok(EngineResult::Object(parent.parameters.current_object_engine_result.clone()));
        }
        let name = match ty {
            Type::Named(name) | Type::NonNullNamed(name) => name,
            Type::List(item_type) | Type::NonNullList(item_type) => {
                let EngineValue::List(items) = value else {
                    return Err(illegal_state(format!("Expected data to be an Iterable, was {}.", kind_of(value))));
                };
                let cells = items.iter().enumerate().map(|(index, item)| self.item(item_type, index, item, policy));
                return Ok(EngineResult::List(cells.collect::<Outcome<_>>()?));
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
                    let message = format!("Runtime Object type '{object_name}' is not a possible type for '{name}'.");
                    UnresolvedTypeException(message)
                })?
            }
            _ => return Err(illegal_state("ObjectEngineResult must wrap a GraphQLObjectType.")),
        };
        let lazy = as_object_data(value).and_then(|data| LazyEngineObjectData::of(&data));
        Ok(EngineResult::Object(match lazy {
            Some(lazy) => resolve_lazy_object(&self.parameters, object_type, lazy),
            None => ObjectEngineResult::new(object_type, None),
        }))
    }

    /// The access check of an item's type only starts when the item is known.
    fn item(
        &self,
        item_type: &Type,
        index: usize,
        item: &EngineValue,
        policy: ResolutionPolicy,
    ) -> Outcome<FieldCell> {
        let fetched = to_fetched_value(&self.parameters, item.clone());
        new_cell_with(|setter| {
            let result = Arc::new(self.build(item_type, fetched, policy)?);
            setter.set(RAW_VALUE_SLOT, Value::Sync(SlotValue::Raw(result.clone())))?;
            let check = match &result.engine_result {
                EngineResult::Object(object) => {
                    let registry = &self.parameters.request.dispatcher_registry;
                    if registry.type_checker(&object.object_type().name).is_some() {
                        let parameters = self.parameters.for_list_item(index)?;
                        let environment = DataFetchingEnvironment::new(&parameters)?;
                        type_check(&parameters, &environment, object, &result)?
                    } else {
                        Value::Sync(SlotValue::Null)
                    }
                }
                _ => Value::Sync(SlotValue::Null),
            };
            setter.set(ACCESS_CHECK_SLOT, check)
        })
    }
}

fn kind_of(value: &EngineValue) -> &'static str {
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

async fn resolve_lazy_data(
    parameters: &Arc<ExecutionParameters>,
    object_type: &GraphQLObjectType,
    lazy: &LazyEngineObjectData,
) -> Outcome<Option<Arc<dyn EngineObjectData>>> {
    let resolver = parameters.request.dispatcher_registry.node_resolver(&object_type.name);
    let observation = parameters.constants.instrumentation.begin_node_fetching(&NodeFetchingParameters {
        required_by: parameters.query_plan.attribution.clone(),
        resolver_metadata: resolver.map(|resolver| resolver.resolver_metadata().clone()),
    })?;
    dispatched(&observation)?;
    let context = parameters.engine_execution_context();
    let resolve = async {
        let selections = engine_selection_set(parameters, &context)?;
        let selections = selections.ok_or_else(|| illegal_state("Expected selections for an object"))?;
        lazy.resolve_data(&selections, &context).await
    };
    let data = resolve.await;
    completed(&observation, data.as_ref().map(|_| &()))?;
    data
}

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
            dispatch_object(&object_parameters, mode_for(parameters, object.object_type()))
        }
        (EngineResult::List(_), _) => Err(illegal_state("Expected iterable engineResult only for a list type")),
        (EngineResult::Null | EngineResult::Leaf(_), _) => Ok(Dispatch::done()),
    }
}
