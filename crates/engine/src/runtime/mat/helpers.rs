use std::fmt;
use std::sync::Arc;

use viaduct_errors::exceptions::TenantResolverException;
use viaduct_errors::throwable::{Throwable, ViaductException};

use super::{filter_plan, key_tree, KeyTree, MatResult, MatSource, PlanContext, Segment};
use crate::api::engine_object_data::{EngineObjectData, GraphQLObjectType};
use crate::api::engine_value::EngineValue;
use crate::api::resolution_policy::ResolutionPolicy;
use crate::api::result_path::ResultPath;
use crate::deferred::deferred::Outcome;
use crate::runtime::exceptions::{
    unwrap_concurrency_wrappers, unwrap_exception_for_error, FieldFetchingException, InternalEngineException,
};
use crate::runtime::execution::collect_fields::CollectedField;
use crate::runtime::execution::field_helpers::{illegal_state, result_key};
use crate::runtime::execution::parameters::ExecutionParameters;
use crate::runtime::query_plan::QueryPlan;
use crate::runtime::resolvers::data_fetcher::field_location;

/// The plan to materialize these fields of the current object.
pub fn materialization_plan(parameters: &ExecutionParameters, shape: &KeyTree) -> Outcome<Arc<QueryPlan>> {
    let shape = shape.without_empty_type_branches();
    let object_type = Some(&parameters.current_object_engine_result.object_type().name);
    let (plan, source) = (&parameters.query_plan, &parameters.selection_set);
    let mut plan = filter_plan(plan, &shape, &PlanContext::new(parameters), source, object_type)?;
    // The variables have their values already. They must not be resolved again in another place.
    plan.variables_resolvers = Vec::new();
    plan.child_plan_ids = Vec::new();
    let plan = Arc::new(plan);
    let missing = shape.minus(&key_tree(&plan, parameters, &plan.selection_set, object_type)?);
    if !missing.is_empty() {
        return Err(illegal_state(format!("Materialization plan omitted requested selections {missing:?}")));
    }
    Ok(plan)
}

/// Why a materialization failed.
#[derive(Debug)]
struct MaterializationException {
    message: String,
    cause: Option<Throwable>,
}
impl fmt::Display for MaterializationException {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}
impl std::error::Error for MaterializationException {}
impl ViaductException for MaterializationException {
    fn throwable_cause(&self) -> Option<&Throwable> {
        self.cause.as_ref()
    }
}

/// An exception of the engine, at the place of the parameters. A cause that is one already is kept.
pub fn materialization_exception(
    message: String,
    parameters: Option<&ExecutionParameters>,
    cause: Option<Throwable>,
) -> Throwable {
    if let Some(internal) = cause.as_ref().filter(|cause| cause.is::<InternalEngineException>()) {
        return internal.clone();
    }
    let path = parameters.map_or_else(ResultPath::root, |parameters| parameters.path().clone());
    let location = parameters.and_then(|parameters| field_location(parameters, parameters.field.as_ref()?));
    InternalEngineException::wrap(MaterializationException { message, cause }.into(), path, location)
}

/// Records a failure, which is reported by the fields that read the result.
pub(crate) fn failed_result(
    mat_name: &str,
    requested: &KeyTree,
    parameters: &ExecutionParameters,
    failure: Throwable,
) -> MatResult {
    let attributed = unwrap_concurrency_wrappers(&failure);
    let original = unwrap_exception_for_error(attributed);
    let failure = if original.is_tenant() {
        original.clone()
    } else if attributed.is::<TenantResolverException>() || attributed.is::<FieldFetchingException>() {
        attributed.clone()
    } else {
        let message = format!("mat {mat_name} failed when materialized for {requested:?}: {}", &*failure);
        materialization_exception(message, Some(parameters), Some(failure))
    };
    MatResult::new(requested.clone(), Err(failure))
}

fn parent_supplies(parameters: &ExecutionParameters, field: &CollectedField) -> Outcome<bool> {
    let source = parameters.current_object_engine_result.mat_source();
    let parent_type = parameters.step_info.object_type()?;
    Ok(source.is_some_and(|source| source.supplies_field(parent_type, field.field_name())))
}

/// Whether the resolver of the field can be run again for more fields of its value.
pub fn is_field_mat_backed(parameters: &ExecutionParameters, field: &CollectedField) -> Outcome<bool> {
    let request = &parameters.request;
    let source = parameters.current_object_engine_result.mat_source();
    let parent_policy = source.map_or(parameters.resolution_policy, |source| source.field_resolution_policy());
    if !request.mat.is_enabled
        || parent_policy == ResolutionPolicy::ParentManaged
        // A supplied field is covered by the ledger of the value that supplies it.
        || parent_supplies(parameters, field)?
    {
        return Ok(false);
    }
    let parent_type = &parameters.step_info.object_type()?.name;
    Ok(request.mat.is_field_eligible(&request.dispatcher_registry, parent_type, field.field_name()))
}

/// Whether nodes of this type are resolved for the fields that are asked for.
pub fn is_node_mat_backed(parameters: &ExecutionParameters, object_type: &str) -> bool {
    let request = &parameters.request;
    let resolver = request.dispatcher_registry.node_resolver(object_type);
    request.mat.is_enabled && resolver.is_some_and(|resolver| resolver.is_selective())
}

/// The source of an object that came with its parent. `None` if it did not.
pub fn embedded_mat_source(
    parameters: &ExecutionParameters,
    field: &CollectedField,
    object_type: &GraphQLObjectType,
    indices: &[usize],
    resolution_policy: ResolutionPolicy,
) -> Outcome<Option<Arc<MatSource>>> {
    let request = &parameters.request;
    let parent = &parameters.current_object_engine_result;
    let Some(source) = parent.mat_source().filter(|_| request.mat.is_enabled) else { return Ok(None) };
    let is_parent_managed = source.field_resolution_policy() == ResolutionPolicy::ParentManaged;
    if is_parent_managed && resolution_policy == ResolutionPolicy::Standard {
        return Ok(None);
    }
    let parent_type = &parameters.step_info.object_type()?.name;
    let has_resolver = request.dispatcher_registry.field_resolver(parent_type, field.field_name()).is_some();
    if has_resolver && !is_parent_managed && !parent_supplies(parameters, field)? {
        return Ok(None);
    }
    Ok(Some(Arc::new(MatSource::Embedded {
        parent_type: parent.object_type().clone(),
        parent: source.clone(),
        segment: Segment {
            object_type: object_type.name.clone(),
            key: result_key(parameters, field)?,
            indices: indices.to_vec(),
        },
        field_resolution_policy: resolution_policy,
    })))
}

/// The object in the value of a field that was resolved again. `indices` tell which one if it is a
/// list.
pub(crate) fn materialized_object(
    parameters: &ExecutionParameters,
    value: &EngineValue,
    indices: &[usize],
) -> Outcome<Option<Arc<dyn EngineObjectData>>> {
    use crate::runtime::execution::field_helpers::{to_fetched_value, unwrap_resolution_value};
    use crate::runtime::execution::field_resolver::kind_of;

    let coordinate = format!("{}.{}", parameters.step_info.object_type()?.name, parameters.field()?.field_name());
    let fail = |what: String| {
        let message = format!("materialization for {coordinate} returned {what}");
        Err(materialization_exception(message, Some(parameters), None))
    };
    let unwrapped = |value: &EngineValue| unwrap_resolution_value(value, ResolutionPolicy::Standard).0.clone();
    let mut current = unwrapped(value);
    for &index in indices {
        let items = match &current {
            EngineValue::Null => return Ok(None),
            EngineValue::List(items) => items,
            other => return fail(format!("{} instead of Iterable", kind_of(other))),
        };
        let Some(item) = items.get(index) else {
            return fail(format!("{} items, expected index {index}", items.len()));
        };
        let item = to_fetched_value(parameters, item.clone());
        parameters.error_accumulator.add_all(item.errors);
        current = unwrapped(&item.value);
    }
    if current.is_null() {
        return Ok(None);
    }
    match crate::runtime::object_data::lazy::as_object_data(&current) {
        Some(data) => Ok(Some(data)),
        None => fail(format!("{} instead of EngineObjectData", kind_of(&current))),
    }
}
