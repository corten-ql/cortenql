// Draft only. Source core/tenant/runtime/src/test/kotlin/viaduct/tenant/runtime/execution/defaultnoderesolver/KotlinDefaultQueryNodeResolverContractTest.kt
use std::collections::{HashMap, HashSet};
use vd_tenant_api::resolver::Resolver;

// Kotlin line 8
pub struct KotlinDefaultQueryNodeResolverContractTest {

}

impl KotlinDefaultQueryNodeResolverContractTest {
    pub fn new() -> Self {
        Self {  }
    }
}

pub struct KotlinDefaultQueryNodeResolverContractTest_TestUserResolver {

}

impl KotlinDefaultQueryNodeResolverContractTest_TestUserResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> TestUser {
        return TestUser::Builder::new(ctx)::id(ctx.id)::name("user name".to_owned())::build();
    }
}
