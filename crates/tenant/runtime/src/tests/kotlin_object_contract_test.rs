// Draft only. Source core/tenant/runtime/src/test/kotlin/viaduct/tenant/runtime/execution/objectresolver/KotlinObjectContractTest.kt
use std::collections::{HashMap, HashSet};
use vd_tenant_api::resolver::Resolver;

// Kotlin line 9
pub struct KotlinObjectContractTest {

}

impl KotlinObjectContractTest {
    pub fn new() -> Self {
        Self {  }
    }
}

pub struct KotlinObjectContractTest_Query_GreetingResolver {

}

impl KotlinObjectContractTest_Query_GreetingResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> Inferred { Foo::Builder::new(ctx)::build() }
}

pub struct KotlinObjectContractTest_Foo_BazResolver {

}

impl KotlinObjectContractTest_Foo_BazResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> String { "world".to_owned() }
}

pub struct KotlinObjectContractTest_Foo_NestedResolver {

}

impl KotlinObjectContractTest_Foo_NestedResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> Inferred { NestedFoo::Builder::new(ctx)::build() }
}

pub struct KotlinObjectContractTest_NestedFoo_ValueResolver {

}

impl KotlinObjectContractTest_NestedFoo_ValueResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> String { "nested_value".to_owned() }
}

pub struct KotlinObjectContractTest_Foo_ShorthandBarResolver {

}

impl KotlinObjectContractTest_Foo_ShorthandBarResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> Inferred { ctx.get_object_value().get("baz".to_owned(), todo!("translate ClassLiteralExpression at Kotlin line 32")) }
}

pub struct KotlinObjectContractTest_Foo_FragmentBarResolver {

}

impl KotlinObjectContractTest_Foo_FragmentBarResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> String {
        let baz = ctx.get_object_value().get("baz".to_owned(), todo!("translate ClassLiteralExpression at Kotlin line 47"));
        let nested = ctx.get_object_value().get("nested".to_owned(), todo!("translate ClassLiteralExpression at Kotlin line 48"));
        return todo!("translate StringTemplateExpression at Kotlin line 49");
    }
}

pub struct KotlinObjectContractTest_Query_FooListResolver {

}

impl KotlinObjectContractTest_Query_FooListResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> Vec<Foo> {
        return vec![Foo::Builder::new(ctx)::build(), Foo::Builder::new(ctx)::build(), Foo::Builder::new(ctx)::build()];
    }
}

pub struct KotlinObjectContractTest_Query_NestedFooListResolver {

}

impl KotlinObjectContractTest_Query_NestedFooListResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> Vec<NestedFoo> {
        return vec![NestedFoo::Builder::new(ctx)::build(), NestedFoo::Builder::new(ctx)::build()];
    }
}

pub struct KotlinObjectContractTest_Query_FooWithArgsResolver {

}

impl KotlinObjectContractTest_Query_FooWithArgsResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> Foo {
        ctx.arguments.message.unwrap_or_else(|| "default message".to_owned());
        ctx.arguments.count.unwrap_or_else(|| 0);
        return Foo::Builder::new(ctx)::build();
    }
}

pub struct KotlinObjectContractTest_Foo_MessageResolver {

}

impl KotlinObjectContractTest_Foo_MessageResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> String {
        return "message from resolver".to_owned();
    }
}

pub struct KotlinObjectContractTest_Query_PersonByNameResolver {

}

impl KotlinObjectContractTest_Query_PersonByNameResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> Person {
        let name = ctx.arguments.name;
        let address = Address::Builder::new(ctx)::street("123 Main St".to_owned())::city("San Francisco".to_owned())::country("USA".to_owned())::build();
        return Person::Builder::new(ctx)::name(name)::age(30)::address(address)::build();
    }
}

pub struct KotlinObjectContractTest_Person_FullAddressResolver {

}

impl KotlinObjectContractTest_Person_FullAddressResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> String {
        let address = ctx.get_object_value().get_address_or_throw().unwrap_or_else(|| return "No address".to_owned());
        return todo!("translate StringTemplateExpression at Kotlin line 109");
    }
}

pub struct KotlinObjectContractTest_Person_GreetingResolver {

}

impl KotlinObjectContractTest_Person_GreetingResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> String { "Hello!".to_owned() }
}
