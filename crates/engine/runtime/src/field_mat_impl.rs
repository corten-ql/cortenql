// Draft only. Source core/engine/runtime/src/main/kotlin/viaduct/engine/runtime/execution/FieldMatImpl.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::engine_execution_context::EngineExecutionContext;
use vd_engine_api::engine_object_data::EngineObjectData;
use vd_engine_api::resolution_policy::ResolutionPolicy;
use crate::key_tree::KeyTree;
use crate::key_tree::KeyTreeFilter;
use crate::mat::Mat;
use crate::mat_result::MatResult;

// Kotlin line 13
pub struct FieldMatImpl {
    parameters: ExecutionParameters,
    output_selection_set_filter: KeyTreeFilter,
    resolution_policy: ResolutionPolicy,
    materialize: MatFn,
    field: Inferred,
    initial_coverage: KeyTree,
}

impl FieldMatImpl {
    pub fn new(parameters: ExecutionParameters, output_selection_set_filter: KeyTreeFilter, resolution_policy: ResolutionPolicy, materialize: MatFn) -> Self {
        Self { parameters, output_selection_set_filter, resolution_policy, materialize, field: todo!("translate CallExpression at Kotlin line 52"), initial_coverage: parameters.query_plan.key_tree(parameters, self.field, output_selection_set_filter) }
    }

    pub fn to_string(&self) -> String { todo!("translate StringTemplateExpression at Kotlin line 69") }

    pub fn result_from_initial_fetch(&self, source: EngineObjectData) -> MatResult { result(source, self.initial_coverage, self.parameters) }

    pub async fn invoke(&self, key_tree: KeyTree, selection_handle: ExecutionHandle) -> MatResult {
        let selection_parameters = selection_handle.as_execution_parameters();
        let materialized = todo!("translate TryExpression at Kotlin line 90");
        return result(materialized.source, key_tree, selection_parameters, materialized.launch_after_record);
    }

    fn result(&self, source: Option<EngineObjectData>, requested_coverage: KeyTree, selection_parameters: ExecutionParameters, launch_after_record: Box<dyn Fn() -> ()>) -> MatResult { MatResult::new(requested_coverage, Result::success(source), launch_after_record, todo!("translate LambdaExpression at Kotlin line 116")) }
}

pub trait FieldMatImpl_MatFn {
    async fn invoke(&self, requested_shape: KeyTree, selection_parameters: ExecutionParameters) -> Materialized;
}

pub struct FieldMatImpl_Materialized {
    pub source: Option<EngineObjectData>,
    pub launch_after_record: Box<dyn Fn() -> ()>,
}

impl FieldMatImpl_Materialized {
    pub fn new(source: Option<EngineObjectData>, launch_after_record: Box<dyn Fn() -> ()>) -> Self {
        Self { source, launch_after_record }
    }
}
