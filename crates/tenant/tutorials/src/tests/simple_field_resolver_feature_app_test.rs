// Draft only. Source core/tenant/tutorials/src/test/kotlin/viaduct/tenant/tutorial01/SimpleFieldResolverFeatureAppTest.kt
use std::collections::{HashMap, HashSet};
use vd_tenant_api::resolver::Resolver;

// Kotlin line 10
pub struct SimpleFieldResolverFeatureAppTest {

}

impl SimpleFieldResolverFeatureAppTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn query_returns_a_field_resolver(&self) {
        execute(todo!("translate StringTemplateExpression at Kotlin line 68").trim_indent()).todo!("translate CallExpression at Kotlin line 73");
    }
}

pub struct SimpleFieldResolverFeatureAppTest_FooResolver {

}

impl SimpleFieldResolverFeatureAppTest_FooResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> String {
        return "bar".to_owned();
    }
}
