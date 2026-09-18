// Draft only. Source core/tenant/runtime/src/test/kotlin/viaduct/tenant/runtime/execution/trivial/ObjectFeatureAppTest.kt
use std::collections::{HashMap, HashSet};
use vd_tenant_api::resolver::Resolver;

// Kotlin line 10
pub struct ObjectFeatureAppTest {

}

impl ObjectFeatureAppTest {
    pub fn new() -> Self {
        Self {  }
    }
}

pub struct ObjectFeatureAppTest_Query_GreetingResolver {

}

impl ObjectFeatureAppTest_Query_GreetingResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> Inferred { Foo::Builder::new(ctx)::build() }
}

pub struct ObjectFeatureAppTest_Foo_BazResolver {

}

impl ObjectFeatureAppTest_Foo_BazResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> String { "world".to_owned() }
}

pub struct ObjectFeatureAppTest_Foo_NestedResolver {

}

impl ObjectFeatureAppTest_Foo_NestedResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> Inferred { NestedFoo::Builder::new(ctx)::build() }
}

pub struct ObjectFeatureAppTest_NestedFoo_ValueResolver {

}

impl ObjectFeatureAppTest_NestedFoo_ValueResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> String { "nested_value".to_owned() }
}

pub struct ObjectFeatureAppTest_Foo_ShorthandBarResolver {

}

impl ObjectFeatureAppTest_Foo_ShorthandBarResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> Inferred { ctx.get_object_value().get("baz".to_owned(), todo!("translate ClassLiteralExpression at Kotlin line 46")) }
}

pub struct ObjectFeatureAppTest_Foo_FragmentBarResolver {

}

impl ObjectFeatureAppTest_Foo_FragmentBarResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> String {
        let baz = ctx.get_object_value().get("baz".to_owned(), todo!("translate ClassLiteralExpression at Kotlin line 62"));
        let nested = ctx.get_object_value().get("nested".to_owned(), todo!("translate ClassLiteralExpression at Kotlin line 63"));
        return todo!("translate StringTemplateExpression at Kotlin line 64");
    }
}

pub struct ObjectFeatureAppTest_Query_FooListResolver {

}

impl ObjectFeatureAppTest_Query_FooListResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> Vec<Foo> {
        return vec![Foo::Builder::new(ctx)::build(), Foo::Builder::new(ctx)::build(), Foo::Builder::new(ctx)::build()];
    }
}

pub struct ObjectFeatureAppTest_Query_NestedFooListResolver {

}

impl ObjectFeatureAppTest_Query_NestedFooListResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> Vec<NestedFoo> {
        return vec![NestedFoo::Builder::new(ctx)::build(), NestedFoo::Builder::new(ctx)::build()];
    }
}

pub struct ObjectFeatureAppTest_Query_FooWithArgsResolver {

}

impl ObjectFeatureAppTest_Query_FooWithArgsResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> Foo {
        ctx.arguments.message.unwrap_or_else(|| "default message".to_owned());
        ctx.arguments.count.unwrap_or_else(|| 0);
        return Foo::Builder::new(ctx)::build();
    }
}

pub struct ObjectFeatureAppTest_Foo_MessageResolver {

}

impl ObjectFeatureAppTest_Foo_MessageResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> String {
        return "message from resolver".to_owned();
    }
}
