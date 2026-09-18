// Draft only. Source core/tenant/runtime/src/test/kotlin/viaduct/tenant/runtime/execution/parentfields/ParentFieldsFeatureAppTest.kt
use std::collections::{HashMap, HashSet};
use vd_tenant_api::resolver::Resolver;

// Kotlin line 10
pub struct ParentFieldsFeatureAppTest {

}

impl ParentFieldsFeatureAppTest {
    pub fn new() -> Self {
        Self {  }
    }
}

pub struct ParentFieldsFeatureAppTest_Parents {

}

impl ParentFieldsFeatureAppTest_Parents {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> Vec<Parent> { ctx.arguments.names.or_empty().todo!("translate CallExpression at Kotlin line 14") }
}

pub struct ParentFieldsFeatureAppTest_FirstChild {

}

impl ParentFieldsFeatureAppTest_FirstChild {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> Child { Child::Builder::new(ctx)::build() }
}

pub struct ParentFieldsFeatureAppTest_SecondChild {

}

impl ParentFieldsFeatureAppTest_SecondChild {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> Child { Child::Builder::new(ctx)::build() }
}

pub struct ParentFieldsFeatureAppTest_ParentName {

}

impl ParentFieldsFeatureAppTest_ParentName {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> Option<String> { todo!("translate PostfixExpression at Kotlin line 31").get_name_or_throw() }
}
