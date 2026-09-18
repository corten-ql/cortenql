// Draft only. Source core/tenant/runtime/src/test/kotlin/viaduct/tenant/runtime/execution/IncludeDirectiveFeatureAppTest.kt
use std::collections::{HashMap, HashSet};
use vd_tenant_api::resolver::Resolver;

// Kotlin line 10
pub struct IncludeDirectiveFeatureAppTest {

}

impl IncludeDirectiveFeatureAppTest {
    pub fn new() -> Self {
        Self {  }
    }
}

pub struct IncludeDirectiveFeatureAppTest_Query_FooResolver {

}

impl IncludeDirectiveFeatureAppTest_Query_FooResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> Foo {
        return Foo::Builder::new(ctx)::build();
    }
}

pub struct IncludeDirectiveFeatureAppTest_Query_BooleanResolver {

}

impl IncludeDirectiveFeatureAppTest_Query_BooleanResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> bool {
        return false;
    }
}

pub struct IncludeDirectiveFeatureAppTest_Foo_IValueResolver {

}

impl IncludeDirectiveFeatureAppTest_Foo_IValueResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> i32 {
        return 10;
    }
}

pub struct IncludeDirectiveFeatureAppTest_Query_ThrowerResolver {

}

impl IncludeDirectiveFeatureAppTest_Query_ThrowerResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> Thrower {
        return Thrower::Builder::new(ctx)::build();
    }
}

pub struct IncludeDirectiveFeatureAppTest_Thrower_WillThrowResolver {

}

impl IncludeDirectiveFeatureAppTest_Thrower_WillThrowResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> i32 {
        todo!("map exception to Result at Kotlin line 44");
    }
}

pub struct IncludeDirectiveFeatureAppTest_Foo_SValueResolver {

}

impl IncludeDirectiveFeatureAppTest_Foo_SValueResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> String {
        return "result value".to_owned();
    }
}
