// Draft only. Source core/tenant/codegen/src/test/resources/golden/expected/resolvers/resolverbases/NodeResolvers.kt
use std::collections::{HashMap, HashSet};
use vd_tenant_api::field_value::FieldValue;
use vd_shared_apiannotations::experimental_api::ExperimentalApi;
use vd_shared_apiannotations::internal_api::InternalApi;
use vd_tenant_api::internal_context::InternalContext;
use vd_tenant_api::node_resolver_base::NodeResolverBase;
use vd_tenant_api::node_resolver_for::NodeResolverFor;
use vd_tenant_api::selection_set::SelectionSet;

// Kotlin line 11
pub struct NodeResolvers {

}

impl NodeResolvers {
    pub fn new() -> Self {
        Self {  }
    }
}

pub struct NodeResolvers_User {

}

impl NodeResolvers_User {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> User { todo!("missing body at Kotlin line 15") }

    pub async fn invoke_node_resolver(&self, context: NodeExecutionContext<KotlinAny>) -> Option<KotlinAny> { resolve(Context::new(todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 21"))) }
}

pub struct NodeResolvers_User_Context {
    pub inner: NodeExecutionContext<User>,
}

impl NodeResolvers_User_Context {
    pub fn new(inner: NodeExecutionContext<User>) -> Self {
        Self { inner }
    }
}
