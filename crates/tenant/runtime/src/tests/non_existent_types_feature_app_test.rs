// Draft only. Source core/tenant/runtime/src/test/kotlin/viaduct/tenant/runtime/execution/variables/bootstrap/nonexistenttypes/NonExistentTypesFeatureAppTest.kt
use std::collections::{HashMap, HashSet};
use vd_tenant_api::variables_provider_context::VariablesProviderContext;
use vd_tenant_api::resolver::Resolver;
use vd_tenant_api::variables::Variables;
use vd_tenant_api::variables_provider::VariablesProvider;
use vd_tenant_api::arguments::Arguments;

// Kotlin line 12
pub struct NonExistentTypesFeatureAppTest {

}

impl NonExistentTypesFeatureAppTest {
    pub fn new() -> Self {
        Self {  }
    }
}

pub struct NonExistentTypesFeatureAppTest_Query_FromVariablesProviderResolver {

}

impl NonExistentTypesFeatureAppTest_Query_FromVariablesProviderResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> i32 { ctx.get_object_value().get("intermediary".to_owned(), todo!("translate ClassLiteralExpression at Kotlin line 27")) }
}

pub struct NonExistentTypesFeatureAppTest_Query_FromVariablesProviderResolver_NonExistentTypeVars {

}

impl NonExistentTypesFeatureAppTest_Query_FromVariablesProviderResolver_NonExistentTypeVars {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn provide(&self, context: VariablesProviderContext<Arguments>) -> HashMap<String, Option<KotlinAny>> { map_of(todo!("translate BinaryExpression at Kotlin line 31")) }
}

pub struct NonExistentTypesFeatureAppTest_Query_IntermediaryResolver {

}

impl NonExistentTypesFeatureAppTest_Query_IntermediaryResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> i32 { ctx.arguments.arg }
}

pub struct NonExistentTypesFeatureAppTest_Query_FromArgumentFieldResolver {

}

impl NonExistentTypesFeatureAppTest_Query_FromArgumentFieldResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> i32 { ctx.arguments.arg }
}
