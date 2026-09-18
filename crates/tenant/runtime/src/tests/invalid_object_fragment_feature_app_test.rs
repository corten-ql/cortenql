// Draft only. Source core/tenant/runtime/src/test/kotlin/viaduct/tenant/runtime/execution/invalidfragment/objectfragment/InvalidObjectFragmentFeatureAppTest.kt
use std::collections::{HashMap, HashSet};
use vd_tenant_api::resolver::Resolver;

// Kotlin line 9
pub struct InvalidObjectFragmentFeatureAppTest {

}

impl InvalidObjectFragmentFeatureAppTest {
    pub fn new() -> Self {
        Self {  }
    }
}

pub struct InvalidObjectFragmentFeatureAppTest_Query_GreetingResolver {

}

impl InvalidObjectFragmentFeatureAppTest_Query_GreetingResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> Inferred { Foo::Builder::new(ctx)::build() }
}

pub struct InvalidObjectFragmentFeatureAppTest_Foo_BazResolver {

}

impl InvalidObjectFragmentFeatureAppTest_Foo_BazResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> String { "world".to_owned() }
}

pub struct InvalidObjectFragmentFeatureAppTest_Foo_BarResolver {

}

impl InvalidObjectFragmentFeatureAppTest_Foo_BarResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> Inferred { ctx.get_object_value().get("baz".to_owned(), todo!("translate ClassLiteralExpression at Kotlin line 24")) }
}
