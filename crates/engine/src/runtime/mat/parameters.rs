//! Prepares the request that a read makes to a ledger.
//!
//! The execution knows which fields are selected on the object it is at. A ledger wants a key tree from its
//! own root, and execution parameters for that root. `MatParameters` translates one into the other.
use std::sync::Arc;

use apollo_compiler::Name;

use super::{
    and, FilterResult, KeyTree, LedgerMatSource, LedgerReader, MatLedger, MatPath, OutputFilter, Segment,
    VariableInliner,
};
use crate::api::resolution_policy::ResolutionPolicy;
use crate::runtime::execution::collect_fields::CollectedField;
use crate::runtime::execution::field_helpers::{illegal_state, result_key};
use crate::runtime::execution::object_engine_result::{Key, ObjectEngineResult};
use crate::runtime::execution::parameters::{
    ChildQueryPlanTarget, ExecutionOrigin, ExecutionParameters, PlanParameters,
};
use crate::runtime::query_plan::{Field, Selection, SelectionSet};
use crate::runtime::value::Outcome;

/// What a ledger has to materialize, so that the selected fields of an object can be read.
pub struct MatParameters {
    /// The ledger of the object, or of the object that it came with.
    pub ledger: Arc<dyn MatLedger>,
    /// From the root of the ledger to the object.
    pub path: MatPath,
    /// The fields that the ledger is responsible for, from its root.
    pub requested_shape: KeyTree,
    /// For the object at the root, with selections that lead to the object at the path.
    pub parameters: Arc<ExecutionParameters>,
    /// The global ID, if the object at the root of the ledger is a reference to a node.
    pub root_node_id: Option<String>,
}

impl MatParameters {
    /// The request for the fields of `object`.
    ///
    /// `shape` has the selected fields of the object, which the parameters are for. For a parent-managed object
    /// this first asks the ledger what it has at the object, which may wait. Fails if the object has no source.
    pub async fn create(
        object: &ObjectEngineResult,
        shape: &KeyTree,
        parameters: &Arc<ExecutionParameters>,
    ) -> Outcome<Self> {
        let (source, path, is_parent_managed) = route(object)?;
        let covered = if is_parent_managed { Some(source.ledger.subtree_at(&path).await?) } else { None };
        Self::for_source(source, path, covered, shape, parameters)
    }

    /// `None` if [`create`](Self::create) has to be used, because it must wait. For a parent-managed object that
    /// is the case unless its ledger is parent managed too and already covers the fields.
    pub fn create_if_ready(
        object: &ObjectEngineResult,
        shape: &KeyTree,
        parameters: &Arc<ExecutionParameters>,
    ) -> Outcome<Option<Self>> {
        let (source, path, is_parent_managed) = route(object)?;
        if is_parent_managed && source.field_resolution_policy != ResolutionPolicy::ParentManaged {
            return Ok(None);
        }
        let prepared = Self::for_source(source, path, None, shape, parameters)?;
        Ok(Some(prepared).filter(|prepared| !is_parent_managed || prepared.ledger.covers(&prepared.requested_shape)))
    }

    /// Builds the request from the route of the object.
    ///
    /// First the shape is filtered. With `covered`, which is what the ledger has at a parent-managed object,
    /// introspection fields are dropped and nothing is requested below a top-level field that is covered.
    /// Without it the filter of the source applies, which treats only the root of the ledger as the top level.
    ///
    /// Then the shape and the selections are wrapped in the field of each segment, from the object back to the
    /// root of the ledger. The parameters are those of the object around each field.
    fn for_source(
        source: &LedgerMatSource,
        path: MatPath,
        covered: Option<KeyTree>,
        shape: &KeyTree,
        parameters: &Arc<ExecutionParameters>,
    ) -> Outcome<Self> {
        let shape = match covered {
            Some(covered) => {
                // What is below a covered field is read by the object there, in its own way.
                let traversal = move |object_type: &Name, key: &Key, top_level: bool| match top_level
                    && covered.contains_key(object_type, key)
                {
                    true => FilterResult::KeepWithoutChildren,
                    false => FilterResult::KeepAndRecurse,
                };
                shape.filter(&*and(Arc::new(OutputFilter::unbounded()), Arc::new(traversal)))
            }
            None => shape.filter(&|object_type: &Name, key: &Key, top_level: bool| {
                source.mat_filter.apply(object_type, key, top_level && path.segments.is_empty())
            }),
        };
        let mut shape = shape.without_empty_type_branches();

        // Goes back to the root of the ledger.
        let mut parameters = parameters.clone();
        let mat_batch_depth = parameters.mat_batch_depth;
        for (index, segment) in path.segments.iter().enumerate().rev() {
            let (field_parameters, parent_parameters) = route_to(&parameters, segment)?;
            let parent_type = match index {
                0 => &path.root_type,
                _ => &path.segments[index - 1].object_type,
            };
            shape = shape.wrapped_in(parent_type.clone(), segment.key.clone());
            let selection_set = wrapped_in(&parameters.selection_set, field_parameters.field()?, &field_parameters)?;
            parameters = Arc::new(ExecutionParameters {
                plan: Arc::new(PlanParameters {
                    coerced_variables: parameters.plan.coerced_variables.clone(),
                    query_plan: parameters.plan.query_plan.clone(),
                    query_plan_index: parameters.plan.query_plan_index.clone(),
                    ..PlanParameters::clone(&parent_parameters.plan)
                }),
                selection_set,
                // Going back does not run a resolver again.
                mat_batch_depth,
                ..ExecutionParameters::clone(&parent_parameters)
            });
        }
        Ok(Self {
            ledger: source.ledger.clone(),
            path,
            requested_shape: shape.without_empty_type_branches(),
            parameters,
            root_node_id: source.root_node_id.clone(),
        })
    }

    /// A reader for the fields of the object. It is used once the ledger covers `requested_shape`.
    pub fn reader(&self) -> LedgerReader {
        let reader = self.parameters.request.mat.field_value_reader.clone();
        LedgerReader::new(
            self.ledger.clone(),
            self.path.clone(),
            &self.requested_shape,
            reader,
            self.root_node_id.clone(),
        )
    }
}

/// The ledger of the object, the way to it, and whether its parent is responsible for its fields.
fn route(object: &ObjectEngineResult) -> Outcome<(&LedgerMatSource, MatPath, bool)> {
    let source = object.mat_source().ok_or_else(|| {
        let type_name = &object.object_type().name;
        illegal_state(format!("MatParameters requires a ledger-backed OER, found no backing at {type_name}"))
    })?;
    let (ledger, path) = source.route(object.object_type());
    Ok((ledger, path, source.field_resolution_policy() == ResolutionPolicy::ParentManaged))
}

/// The parameters of the field that the segment is for, and those of the object around it.
///
/// Walks up the origins of the parameters. Fails if no field on the way has the key of the segment.
///
/// Only a field that led to an object counts. What a field requires is read from the object around that field,
/// so the field itself is on the way too, but it did not lead there. Upstream takes it if its key fits, as in
/// `parent { parent { name } }`, and then has the wrong object.
fn route_to(
    parameters: &Arc<ExecutionParameters>,
    segment: &Segment,
) -> Outcome<(Arc<ExecutionParameters>, Arc<ExecutionParameters>)> {
    let mut current = parameters;
    let mut led_to_object = false;
    loop {
        (current, led_to_object) = match &current.origin {
            ExecutionOrigin::Root => {
                let message = format!("Missing ExecutionParameters for materialized segment {segment:?}");
                return Err(illegal_state(message));
            }
            // Others can have a field too, but only these have the variables that it was collected with.
            ExecutionOrigin::Field(parent) => {
                if led_to_object && result_key(current, current.field()?)? == segment.key {
                    return Ok((current.clone(), parent.clone()));
                }
                (parent, false)
            }
            ExecutionOrigin::ObjectTraversal(parent) => (parent, true),
            ExecutionOrigin::ChildQueryPlan(parent, target) => match target {
                ChildQueryPlanTarget::ResolvedFieldObjectResult { .. } => (parent, true),
                // Whoever gave the object did not say whether the field led to it.
                ChildQueryPlanTarget::ExplicitObjectResult(_) => (parent, true),
                _ => (parent, false),
            },
        };
    }
}

/// The field with only these selections. The variables of the field can differ from those of the
/// selections, so they are replaced by their values.
fn wrapped_in(
    selection_set: &Arc<SelectionSet>,
    field: &Arc<CollectedField>,
    parameters: &ExecutionParameters,
) -> Outcome<Arc<SelectionSet>> {
    let field = VariableInliner::new(parameters)?.collected_field(field)?;
    let occurrences = field.occurrences().iter();
    let selections = occurrences.map(|occurrence| {
        let field = Field::clone(&occurrence.field);
        Selection::Field(Arc::new(Field { selection_set: Some(selection_set.clone()), ..field }))
    });
    let object_type = parameters.current_object_engine_result.object_type().name.clone();
    Ok(Arc::new(SelectionSet::new(object_type, selections.collect())))
}
