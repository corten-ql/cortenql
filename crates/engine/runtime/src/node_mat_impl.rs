// Draft only. Source core/engine/runtime/src/main/kotlin/viaduct/engine/runtime/execution/NodeMatImpl.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::engine_execution_context::EngineExecutionContext;
use vd_engine_api::engine_object_data::EngineObjectData;
use vd_engine_api::engine_selection_set::EngineSelectionSet;
use vd_engine_api::node_engine_object_data::NodeEngineObjectData;
use crate::key_tree::KeyTree;
use crate::mat::Mat;
use crate::mat_result::MatResult;

// Kotlin line 13
pub struct NodeMatImpl {
    ref_: NodeEngineObjectData,
    output_selection_set_filter: NodeOutputSelectionSetFilter,
    materialize: MatFn,
    launch: LaunchFn,
}

impl NodeMatImpl {
    pub fn new(ref_: NodeEngineObjectData, output_selection_set_filter: NodeOutputSelectionSetFilter, materialize: MatFn, launch: LaunchFn) -> Self {
        Self { ref_, output_selection_set_filter, materialize, launch }
    }

    pub fn to_string(&self) -> String { todo!("translate StringTemplateExpression at Kotlin line 59") }

    pub async fn invoke(&self, key_tree: KeyTree, selection_handle: ExecutionHandle) -> MatResult {
        let selection_parameters = selection_handle.as_execution_parameters();
        return todo!("translate TryExpression at Kotlin line 66");
    }

    async fn result_for(&self, key_tree: KeyTree, selection_parameters: ExecutionParameters) -> MatResult {
        let output_key_tree = key_tree.filter(self.output_selection_set_filter).without_empty_type_branches();
        let mat_key_tree = if output_key_tree.is_empty() { key_tree } else { output_key_tree };
        let mat_plan = materialization_plan(selection_parameters, mat_key_tree);
        let selections = FieldExecutionHelpers::engine_selection_set(selection_parameters, self.ref_.type_, mat_plan.selection_set, mat_plan.fragments, mat_plan);
        let source = materialize(selections, selection_parameters);
        let returned_coverage = source.to_key_tree(selection_parameters.engine_execution_context.active_schema.schema, output_key_tree, self.output_selection_set_filter, selection_parameters.engine_execution_context.materialized_field_value_reader);
        return MatResult::new(output_key_tree + returned_coverage, Result::success(source), launch(selection_parameters, mat_plan, mat_key_tree));
    }
}

pub trait NodeMatImpl_MatFn {
    async fn invoke(&self, selections: EngineSelectionSet, selection_parameters: ExecutionParameters) -> EngineObjectData;
}

pub trait NodeMatImpl_LaunchFn {
    fn invoke(&self, selection_parameters: ExecutionParameters, materialization_plan: QueryPlan, requested_shape: KeyTree) -> Box<dyn Fn() -> ()>;
}
