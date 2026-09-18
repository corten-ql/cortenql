// Draft only. Source core/tenant/runtime/src/test/kotlin/viaduct/tenant/runtime/execution/scopes/KotlinScopesContractTest.kt
use std::collections::{HashMap, HashSet};
use vd_tenant_api::resolver::Resolver;

// Kotlin line 8
pub struct KotlinScopesContractTest {

}

impl KotlinScopesContractTest {
    pub fn new() -> Self {
        Self {  }
    }
}

pub struct KotlinScopesContractTest_Scope1ValueResolver {

}

impl KotlinScopesContractTest_Scope1ValueResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> TestScope1Object {
        return TestScope1Object::Builder::new(ctx)::str_value("scope 1 value".to_owned())::build();
    }
}

pub struct KotlinScopesContractTest_Scope2ValueResolver {

}

impl KotlinScopesContractTest_Scope2ValueResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> TestScope2Object {
        return TestScope2Object::Builder::new(ctx)::str_value("scope 2 value".to_owned())::build();
    }
}
