// Draft only. Source core/tenant/runtime/src/test/kotlin/viaduct/tenant/runtime/execution/variables/providerexception/VariablesProviderExceptionFeatureAppTest.kt
use std::collections::{HashMap, HashSet};
use vd_tenant_api::variables_provider_context::VariablesProviderContext;
use vd_tenant_api::resolver::Resolver;
use vd_tenant_api::variables::Variables;
use vd_tenant_api::variables_provider::VariablesProvider;
use vd_tenant_api::arguments::Arguments;

// Kotlin line 12
pub struct VariablesProviderExceptionFeatureAppTest {

}

impl VariablesProviderExceptionFeatureAppTest {
    pub fn new() -> Self {
        Self {  }
    }
}

pub struct VariablesProviderExceptionFeatureAppTest_Query_FromVariablesProviderResolver {

}

impl VariablesProviderExceptionFeatureAppTest_Query_FromVariablesProviderResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> i32 { ctx.get_object_value().get("intermediary".to_owned(), todo!("translate ClassLiteralExpression at Kotlin line 27")) }
}

pub struct VariablesProviderExceptionFeatureAppTest_Query_FromVariablesProviderResolver_ThrowingVariablesProvider {

}

impl VariablesProviderExceptionFeatureAppTest_Query_FromVariablesProviderResolver_ThrowingVariablesProvider {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn provide(&self, context: VariablesProviderContext<Arguments>) -> HashMap<String, Option<KotlinAny>> {
        todo!("map exception to Result at Kotlin line 32");
    }
}

pub struct VariablesProviderExceptionFeatureAppTest_Query_IntermediaryResolver {

}

impl VariablesProviderExceptionFeatureAppTest_Query_IntermediaryResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> i32 { ctx.arguments.arg }
}

pub struct VariablesProviderExceptionFeatureAppTest_Query_FromArgumentFieldResolver {

}

impl VariablesProviderExceptionFeatureAppTest_Query_FromArgumentFieldResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> i32 { ctx.arguments.arg }
}

pub struct VariablesProviderExceptionFeatureAppTest_Query_WorkingFieldResolver {

}

impl VariablesProviderExceptionFeatureAppTest_Query_WorkingFieldResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> String { "success".to_owned() }
}
