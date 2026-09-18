// Draft only. Source core/tenant/runtime/src/test/kotlin/viaduct/tenant/runtime/execution/defaults/KotlinDefaultsContractTest.kt
use std::collections::{HashMap, HashSet};
use vd_tenant_api::resolver::Resolver;
use vd_tenant_api::variable::Variable;

// Kotlin line 9
pub struct KotlinDefaultsContractTest {

}

impl KotlinDefaultsContractTest {
    pub fn new() -> Self {
        Self {  }
    }
}

pub struct KotlinDefaultsContractTest_Query_Outer1Resolver {

}

impl KotlinDefaultsContractTest_Query_Outer1Resolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> i32 { ctx.get_object_value().get_inner_or_throw() * 3 }
}

pub struct KotlinDefaultsContractTest_Query_Outer2Resolver {

}

impl KotlinDefaultsContractTest_Query_Outer2Resolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> i32 { ctx.get_object_value().get_inner_or_throw() * 5 }
}

pub struct KotlinDefaultsContractTest_Query_Outer3Resolver {

}

impl KotlinDefaultsContractTest_Query_Outer3Resolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> i32 { ctx.arguments.arg.x * 7 }
}

pub struct KotlinDefaultsContractTest_Query_Outer4Resolver {

}

impl KotlinDefaultsContractTest_Query_Outer4Resolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> i32 { ctx.get_object_value().get_inner_or_throw() * 11 }
}

pub struct KotlinDefaultsContractTest_Query_InnerResolver {

}

impl KotlinDefaultsContractTest_Query_InnerResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> i32 { todo!("translate SafeQualifiedExpression at Kotlin line 36").unwrap_or_else(|| -1) }
}
