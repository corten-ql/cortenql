// Draft only. Source core/tenant/shared/src/main/kotlin/viaduct/tenant/runtime/jvm/NodeBatchContext.kt
use std::collections::{HashMap, HashSet};
use vd_shared_apiannotations::internal_api::InternalApi;
use vd_shared_errors::exceptions::TenantResolverException;
use vd_shared_errors::exceptions::TenantUsageException;
use vd_shared_errors::exceptions::handle_tenant_errors_result_suspend;

// Kotlin line 11
#[derive(Debug, Clone, PartialEq)]
pub struct NodeBatchContext<C> {
    pub context: C,
    pub internal_id: String,
}

impl<C> NodeBatchContext<C> {
    pub fn new(context: C, internal_id: String) -> Self {
        Self { context, internal_id }
    }
}

// Kotlin line 14
#[derive(Debug, Clone, PartialEq)]
pub struct ResolverInput<S, C> {
    pub selector: S,
    pub context: C,
    pub internal_id: String,
}

impl<S, C> ResolverInput<S, C> {
    pub fn new(selector: S, context: C, internal_id: String) -> Self {
        Self { selector, context, internal_id }
    }
}

// Kotlin line 16
pub async fn execute_node_batch<S, C, V, R>(selectors: Vec<S>, type_name: String, input_for: Box<dyn Fn(S) -> NodeBatchContext<C>>, invoke: Box<dyn Fn(Vec<C>) -> HashMap<C, V>>, unwrap: Box<dyn Fn(S, V) -> Result<R>>) -> HashMap<S, Result<R>> {
    let inputs = selectors.todo!("translate CallExpression at Kotlin line 24");
    let resolved_groups = todo!("translate CallExpression at Kotlin line 28");
    return linked_map_of().todo!("translate CallExpression at Kotlin line 33");
}

// Kotlin line 38
async fn resolve_node_batch_group<S, C, V, R>(group: Vec<ResolverInput<S, C>>, type_name: String, invoke: Box<dyn Fn(Vec<C>) -> HashMap<C, V>>, unwrap: Box<dyn Fn(S, V) -> Result<R>>) -> HashMap<S, Result<R>> { todo!("translate CallExpression at Kotlin line 44").todo!("translate CallExpression at Kotlin line 68") }
