// Draft only. Source core/tenant/runtime/src/main/kotlin/viaduct/tenant/runtime/context/NodeExecutionContextImpl.kt
use std::collections::{HashMap, HashSet};
use vd_tenant_api::node_execution_context::SelectiveNodeExecutionContext;
use vd_tenant_api::global_id::GlobalID;
use vd_tenant_api::internal_context::InternalContext;
use vd_tenant_api::selection_set::SelectionSet;
use vd_tenant_api::node_object::NodeObject;
use vd_tenant_api::query::Query;

// Kotlin line 10
pub struct NodeExecutionContextImpl {
    pub base_data: InternalContext,
    pub engine_execution_context_wrapper: EngineExecutionContextWrapper,
    selections: SelectionSet<NodeObject>,
    pub request_context: Option<KotlinAny>,
    pub id: GlobalID<NodeObject>,
    owned_selections: Lazy<SelectionSet<NodeObject>>,
}

impl NodeExecutionContextImpl {
    pub fn new(base_data: InternalContext, engine_execution_context_wrapper: EngineExecutionContextWrapper, selections: SelectionSet<NodeObject>, request_context: Option<KotlinAny>, id: GlobalID<NodeObject>, owned_selections: Lazy<SelectionSet<NodeObject>>) -> Self {
        Self { base_data, engine_execution_context_wrapper, selections, request_context, id, owned_selections }
    }

    pub fn selections(&self) -> Inferred { self.selections }

    pub fn owned_selections(&self) -> Inferred { self.owned_selections.value }
}
