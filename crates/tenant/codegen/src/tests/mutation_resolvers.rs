// Draft only. Source core/tenant/codegen/src/test/resources/golden/expected/resolvers/MutationResolvers.kt
use std::collections::{HashMap, HashSet};
use vd_shared_apiannotations::experimental_api::ExperimentalApi;
use vd_shared_apiannotations::internal_api::InternalApi;
use vd_tenant_api::field_execution_context::FieldExecutionContext;
use vd_tenant_api::internal_context::InternalContext;
use vd_tenant_api::resolver_for::ResolverFor;
use vd_tenant_api::composite_output::CompositeOutput;
use vd_tenant_api::field_value::FieldValue;

// Kotlin line 13
pub struct MutationResolvers {

}

impl MutationResolvers {
    pub fn new() -> Self {
        Self {  }
    }
}

pub struct MutationResolvers_CreateOrder {

}

impl MutationResolvers_CreateOrder {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> Option<Order> { todo!("missing body at Kotlin line 21") }

    pub async fn invoke_field_resolver(&self, context: BaseFieldExecutionContext<KotlinAny, KotlinAny, KotlinAny>) -> Option<KotlinAny> { resolve(Context::new(todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 26"))) }
}

pub struct MutationResolvers_CreateOrder_Context {
    inner: MutationFieldExecutionContext<Query, Mutation, Mutation_CreateOrder_Arguments, Order>,
}

impl MutationResolvers_CreateOrder_Context {
    pub fn new(inner: MutationFieldExecutionContext<Query, Mutation, Mutation_CreateOrder_Arguments, Order>) -> Self {
        Self { inner }
    }
}
