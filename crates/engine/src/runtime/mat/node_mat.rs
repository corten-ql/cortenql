//! The `Mat` of a selective node resolver.
//!
//! `execution::field_resolver` calls `NodeMat::source_for` for a node reference whose type has a selective
//! resolver. Unlike a field, a node has no first value: the ledger starts empty and its first materialization
//! resolves the node.
use std::sync::Arc;

use futures_util::future::{BoxFuture, FutureExt};

use super::helpers::failed_result;
use super::{
    has_resolver, materialization_plan, CoverageFinder, KeyTree, LedgerMatSource, Mat, MatLedgerImpl, MatResult,
    MatSource, OutputFilter, PlanContext,
};
use crate::api::engine_execution_context::ExecutionHandle;
use crate::api::engine_object_data::{EngineObject, NodeReference};
use crate::api::engine_selection_set::EngineSelectionSet;
use crate::api::resolution_policy::ResolutionPolicy;
use crate::deferred::deferred::Outcome;
use crate::runtime::execution::field_resolver::{prepare_plan_launch, with_node_observation};
use crate::runtime::execution::parameters::ExecutionParameters;
use crate::runtime::object_data::lazy::NodeEngineObjectDataImpl;
use crate::runtime::select::ExecutionSelectionSet;

/// Calls the resolver of a node, for the fields that are asked for.
pub struct NodeMat {
    /// The reference to the node, which knows its type and ID and calls the resolver.
    reference: Arc<NodeEngineObjectDataImpl>,
    /// Drops the ID and the fields with their own resolver.
    filter: OutputFilter,
}

impl NodeMat {
    /// The source of the node that this refers to, and its ledger, which has nothing yet.
    pub fn source_for(
        parameters: &ExecutionParameters,
        reference: &Arc<NodeEngineObjectDataImpl>,
    ) -> (MatSource, Arc<MatLedgerImpl>) {
        let filter = OutputFilter::for_node(has_resolver(&parameters.request.dispatcher_registry));
        let mat = Self { reference: reference.clone(), filter: filter.clone() };
        let reader = parameters.request.mat.field_value_reader.clone();
        let ledger = Arc::new(MatLedgerImpl::new(mat.name(), Box::new(mat), reader));
        let source = LedgerMatSource {
            mat_filter: Arc::new(filter),
            root_node_id: Some(NodeReference::id(&**reference).to_owned()),
            ..LedgerMatSource::new(ledger.clone())
        };
        (MatSource::Ledger(source), ledger)
    }

    /// The type and ID of the node, for error messages.
    fn name(&self) -> String {
        format!("{}(id:{})", self.reference.object_type().name, NodeReference::id(&*self.reference))
    }

    /// Resolves the node with the `requested` fields that the node resolver is responsible for.
    ///
    /// The coverage of the result is those fields plus what else the returned object contains. `selection`
    /// are the parameters of the read that needs the fields.
    async fn fetch(&self, requested: &KeyTree, selection: &Arc<ExecutionParameters>) -> Outcome<MatResult> {
        let output = requested.filter(&self.filter).without_empty_type_branches();
        // A field with its own resolver can need the node, even if nothing is read from it.
        let shape = if output.is_empty() { requested } else { &output };
        let plan = materialization_plan(selection, shape)?;
        let type_name = &self.reference.object_type().name;
        let context = PlanContext::new(selection).for_plan(&plan);
        let selections =
            ExecutionSelectionSet::create(&context, type_name, plan.selection_set.clone(), Some(plan.clone()))?;
        let selections: Arc<dyn EngineSelectionSet> = Arc::new(selections);
        let context = selection.engine_execution_context();
        let resolve = self.reference.resolve_data(&selections, &context);
        let data = with_node_observation(selection, type_name, resolve).await?;

        let finder = CoverageFinder {
            schema: selection.schema().clone(),
            selections: output.clone(),
            filter: self.filter.clone(),
            reader: selection.request.mat.field_value_reader.clone(),
            policy: ResolutionPolicy::Standard,
        };
        let coverage = output.plus(&finder.find(Some(&data)).await?);
        let launch_after_record = prepare_plan_launch(selection, &plan, shape)?;
        Ok(MatResult { launch_after_record, ..MatResult::new(coverage, Ok(Some(data))) })
    }
}

impl Mat for NodeMat {
    fn materialize<'a>(
        &'a self,
        requested: &'a KeyTree,
        selection_handle: &'a Arc<dyn ExecutionHandle>,
    ) -> BoxFuture<'a, Outcome<MatResult>> {
        async move {
            let selection = ExecutionParameters::from_handle(selection_handle)?;
            match self.fetch(requested, &selection).await {
                Err(failure) if !failure.is_cancellation() => {
                    Ok(failed_result(&self.name(), requested, &selection, failure))
                }
                result => result,
            }
        }
        .boxed()
    }

    fn clear(&self) {
        self.reference.clear();
    }
}
