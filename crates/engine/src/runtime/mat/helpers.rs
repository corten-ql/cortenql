//! Functions that the two kinds of `Mat` and the execution share: the plan of a materialization, its failures,
//! and the decision whether an object can be materialized.
use std::fmt;
use std::sync::Arc;

use cortenql_errors::exceptions::TenantResolverException;
use cortenql_errors::throwable::{CortenQLException, Throwable};

use super::{filter_plan, key_tree, KeyTree, MatResult, MatSource, PlanContext, Segment};
use crate::api::engine_object_data::{EngineObjectData, GraphQLObjectType};
use crate::api::engine_value::EngineValue;
use crate::api::resolution_policy::ResolutionPolicy;
use crate::api::result_path::ResultPath;
use crate::runtime::exceptions::{
    unwrap_concurrency_wrappers, unwrap_exception_for_error, FieldFetchingException, InternalEngineException,
};
use crate::runtime::execution::collect_fields::CollectedField;
use crate::runtime::execution::field_helpers::{illegal_state, result_key};
use crate::runtime::execution::parameters::ExecutionParameters;
use crate::runtime::query_plan::QueryPlan;
use crate::runtime::resolvers::data_fetcher::field_location;
use crate::runtime::value::Outcome;

/// The plan to materialize these fields of the current object.
///
/// It is the plan of the parameters, cut down to `shape`. It has no variable resolvers and no child plans,
/// because the variables have their values already. Fails if the plan cannot give every field of `shape`.
pub fn materialization_plan(parameters: &ExecutionParameters, shape: &KeyTree) -> Outcome<Arc<QueryPlan>> {
    let shape = shape.without_empty_type_branches();
    let object_type = Some(&parameters.current_object_engine_result.object_type().name);
    let (plan, source) = (&parameters.plan.query_plan, &parameters.selection_set);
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
    /// The failure of the resolver, if there was one.
    cause: Option<Throwable>,
}
impl fmt::Display for MaterializationException {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}
impl std::error::Error for MaterializationException {}
impl CortenQLException for MaterializationException {
    fn throwable_cause(&self) -> Option<&Throwable> {
        self.cause.as_ref()
    }
}

/// An exception of the engine, at the place of the parameters. A cause that is one already is kept.
///
/// Without parameters the exception is at the root path and has no location.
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
///
/// A failure of a tenant is kept as it is, so that it is reported like any resolver failure. Everything else
/// becomes an engine exception that names the mat and what was requested.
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

/// Whether the value that the current object came from supplies this field, although it has a resolver.
fn parent_supplies(parameters: &ExecutionParameters, field: &CollectedField) -> Outcome<bool> {
    let source = parameters.current_object_engine_result.mat_source();
    let parent_type = parameters.step_info.object_type()?;
    Ok(source.is_some_and(|source| source.supplies_field(parent_type, field.field_name())))
}

/// Whether the resolver of the field can be run again for more fields of its value.
///
/// It can if materialization is enabled, the current object is not parent managed, the object does not get the
/// field from the value it came with, and the settings make the field eligible.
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
    let resolver = request.dispatcher_registry.field_resolver(parent_type, field.field_name());
    Ok(resolver.is_some_and(|resolver| resolver.is_selective()))
}

/// Whether nodes of this type are resolved for the fields that are asked for: materialization is enabled and
/// the node resolver of the type is selective.
pub fn is_node_mat_backed(parameters: &ExecutionParameters, object_type: &str) -> bool {
    let request = &parameters.request;
    let resolver = request.dispatcher_registry.node_resolver(object_type);
    request.mat.is_enabled && resolver.is_some_and(|resolver| resolver.is_selective())
}

/// The source of an object that came with its parent. `None` if it did not.
///
/// The object is embedded if the current object has a source and the field has no resolver, or the parent is
/// parent managed, or the parent supplies the field. A standard object below a parent-managed one is not.
/// `indices` are the positions of the object in the value of the field.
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
///
/// `None` if the object, or a list on the way, is null. Fails if the value does not have the shape that
/// `indices` expect or does not end in an object. Errors of list items are added to the error accumulator.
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
        parameters.plan.error_accumulator.add_all(item.errors);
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
