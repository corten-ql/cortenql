// Draft only. Source core/tenant/tutorials/src/test/kotlin/viaduct/tenant/tutorial02/SimpleNodeResolverFeatureAppTest.kt
use std::collections::{HashMap, HashSet};
use vd_tenant_api::resolver::Resolver;

// Kotlin line 11
pub trait SimpleNodeResolverFeatureAppTest {
    fn query_returns_a_node_through_node_resolver(&self) {
        execute(todo!("translate StringTemplateExpression at Kotlin line 105").trim_indent()).todo!("translate CallExpression at Kotlin line 113");
    }
}

pub struct SimpleNodeResolverFeatureAppTest_FooNodeResolver {

}

impl SimpleNodeResolverFeatureAppTest_FooNodeResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> Foo {
        let internal_id = ctx.id.internal_id;
        let message = todo!("translate WhenExpression at Kotlin line 69");
        return Foo::Builder::new(ctx)::id(ctx.id)::bar(message)::build();
    }
}

pub struct SimpleNodeResolverFeatureAppTest_fooResolver {

}

impl SimpleNodeResolverFeatureAppTest_fooResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> Foo {
        let global_id = ctx.global_id_for(Foo::reflection, ctx.arguments.id);
        return ctx.ref_(global_id);
    }
}
