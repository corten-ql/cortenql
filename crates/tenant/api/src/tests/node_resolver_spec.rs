// Draft only. Source core/tenant/api/src/testFixtures/kotlin/viaduct/api/testing/spec/NodeResolverSpec.kt
use std::collections::{HashMap, HashSet};
use crate::node_execution_context::NodeExecutionContext;
use crate::global_id::GlobalID;
use crate::internal_context::InternalContext;
use crate::selection_set_factory::SelectionSetFactory;
use crate::tests::execution_context_mocks::MockNodeExecutionContext;
use crate::tests::base_node_spec::BaseNodeSpec;
use crate::node_object::NodeObject;
use vd_shared_apiannotations::experimental_api::ExperimentalApi;
use vd_shared_apiannotations::internal_api::InternalApi;

// Kotlin line 13
pub struct NodeResolverSpec<T> {
    pub id: Option<GlobalID<T>>,
}

impl<T> NodeResolverSpec<T> {
    pub fn new() -> Self {
        Self { id: None }
    }

    pub fn create_context(&self, resolver_class: Class<KotlinAny>, internal_context: InternalContext, selection_set_factory: SelectionSetFactory) -> NodeExecutionContext<T> {
        let resolved_id = todo!("translate CallExpression at Kotlin line 26");
        let ctx_k_class = get_node_context_k_class(resolver_class);
        let query_results_map = build_query_results_map(internal_context, selection_set_factory);
        let inner_ctx = MockNodeExecutionContext::new(resolved_id, request_context, selections, internal_context, query_results_map, selection_set_factory, reference_spy);
        return ctx_k_class.wrap_or_return(inner_ctx);
    }
}
