// Draft only. Source core/tenant/runtime/src/test/kotlin/viaduct/tenant/runtime/execution/backingdata/KotlinBackingDataContractTest.kt
use std::collections::{HashMap, HashSet};
use vd_tenant_api::resolver::Resolver;

// Kotlin line 9
#[derive(Debug, Clone, PartialEq)]
pub struct BackingDataValue {
    pub i: i32,
    pub s: String,
}

impl BackingDataValue {
    pub fn new(i: i32, s: String) -> Self {
        Self { i, s }
    }
}

// Kotlin line 11
pub struct KotlinBackingDataContractTest {

}

impl KotlinBackingDataContractTest {
    pub fn new() -> Self {
        Self {  }
    }
}

pub struct KotlinBackingDataContractTest_Query_FooResolver {

}

impl KotlinBackingDataContractTest_Query_FooResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> Inferred { Foo::Builder::new(ctx)::build() }
}

pub struct KotlinBackingDataContractTest_Foo_BackingDataValueResolver {

}

impl KotlinBackingDataContractTest_Foo_BackingDataValueResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> Inferred { BackingDataValue::new(10, "Hello, World!".to_owned()) }
}

pub struct KotlinBackingDataContractTest_Foo_IValueResolver {

}

impl KotlinBackingDataContractTest_Foo_IValueResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> Inferred { ctx.get_object_value().get("backingDataValue".to_owned(), todo!("translate ClassLiteralExpression at Kotlin line 24")).i }
}

pub struct KotlinBackingDataContractTest_Foo_SValueResolver {

}

impl KotlinBackingDataContractTest_Foo_SValueResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> Inferred { ctx.get_object_value().get("backingDataValue".to_owned(), todo!("translate ClassLiteralExpression at Kotlin line 35")).s }
}
