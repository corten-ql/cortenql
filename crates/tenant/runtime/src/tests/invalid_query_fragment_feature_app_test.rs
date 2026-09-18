// Draft only. Source core/tenant/runtime/src/test/kotlin/viaduct/tenant/runtime/execution/invalidfragment/queryfragment/InvalidQueryFragmentFeatureAppTest.kt
use std::collections::{HashMap, HashSet};
use vd_tenant_api::resolver::Resolver;

// Kotlin line 9
pub struct InvalidQueryFragmentFeatureAppTest {

}

impl InvalidQueryFragmentFeatureAppTest {
    pub fn new() -> Self {
        Self {  }
    }
}

pub struct InvalidQueryFragmentFeatureAppTest_Query_GreetingResolver {

}

impl InvalidQueryFragmentFeatureAppTest_Query_GreetingResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> Inferred { Foo::Builder::new(ctx)::build() }
}

pub struct InvalidQueryFragmentFeatureAppTest_Foo_BazResolver {

}

impl InvalidQueryFragmentFeatureAppTest_Foo_BazResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> String { "world".to_owned() }
}

pub struct InvalidQueryFragmentFeatureAppTest_Foo_BarResolver {

}

impl InvalidQueryFragmentFeatureAppTest_Foo_BarResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> Inferred { ctx.get_object_value().get("baz".to_owned(), todo!("translate ClassLiteralExpression at Kotlin line 24")) }
}
