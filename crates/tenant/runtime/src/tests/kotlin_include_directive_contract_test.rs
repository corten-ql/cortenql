// Draft only. Source core/tenant/runtime/src/test/kotlin/viaduct/tenant/runtime/execution/includedirective/KotlinIncludeDirectiveContractTest.kt
use std::collections::{HashMap, HashSet};
use vd_tenant_api::resolver::Resolver;

// Kotlin line 10
pub struct KotlinIncludeDirectiveContractTest {

}

impl KotlinIncludeDirectiveContractTest {
    pub fn new() -> Self {
        Self {  }
    }
}

pub struct KotlinIncludeDirectiveContractTest_Query_FooResolver {

}

impl KotlinIncludeDirectiveContractTest_Query_FooResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> Foo {
        return Foo::Builder::new(ctx)::build();
    }
}

pub struct KotlinIncludeDirectiveContractTest_Query_ThrowerResolver {

}

impl KotlinIncludeDirectiveContractTest_Query_ThrowerResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> Thrower {
        return Thrower::Builder::new(ctx)::build();
    }
}

pub struct KotlinIncludeDirectiveContractTest_Query_BooleanValueResolver {

}

impl KotlinIncludeDirectiveContractTest_Query_BooleanValueResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> bool {
        return false;
    }
}

pub struct KotlinIncludeDirectiveContractTest_Foo_IntValueResolver {

}

impl KotlinIncludeDirectiveContractTest_Foo_IntValueResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> i32 {
        return 10;
    }
}

pub struct KotlinIncludeDirectiveContractTest_Foo_SValueResolver {

}

impl KotlinIncludeDirectiveContractTest_Foo_SValueResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> String {
        return "result value".to_owned();
    }
}

pub struct KotlinIncludeDirectiveContractTest_Thrower_WillThrowResolver {

}

impl KotlinIncludeDirectiveContractTest_Thrower_WillThrowResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> i32 {
        todo!("map exception to Result at Kotlin line 49");
    }
}
