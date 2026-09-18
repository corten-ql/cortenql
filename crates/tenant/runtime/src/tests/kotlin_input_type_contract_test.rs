// Draft only. Source core/tenant/runtime/src/test/kotlin/viaduct/tenant/runtime/execution/inputtype/KotlinInputTypeContractTest.kt
use std::collections::{HashMap, HashSet};
use vd_tenant_api::resolver::Resolver;

// Kotlin line 6
pub struct KotlinInputTypeContractTest {

}

impl KotlinInputTypeContractTest {
    pub fn new() -> Self {
        Self {  }
    }
}

pub struct KotlinInputTypeContractTest_Query_UserByNameResolver {

}

impl KotlinInputTypeContractTest_Query_UserByNameResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> User {
        let input = ctx.arguments.input;
        return User::Builder::new(ctx)::name(input.name)::age(input.age)::balance(input.balance)::serial(input.serial)::build();
    }
}
