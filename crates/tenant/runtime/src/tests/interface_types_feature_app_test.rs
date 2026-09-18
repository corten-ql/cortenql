// Draft only. Source core/tenant/runtime/src/test/kotlin/viaduct/tenant/runtime/execution/variables/bootstrap/interfacetypes/InterfaceTypesFeatureAppTest.kt
use std::collections::{HashMap, HashSet};
use vd_tenant_api::variables_provider_context::VariablesProviderContext;
use vd_tenant_api::resolver::Resolver;
use vd_tenant_api::variables::Variables;
use vd_tenant_api::variables_provider::VariablesProvider;
use vd_tenant_api::arguments::Arguments;

// Kotlin line 12
pub trait InterfaceTypesFeatureAppTest {

}

pub struct InterfaceTypesFeatureAppTest_Query_FromVariablesProviderResolver {

}

impl InterfaceTypesFeatureAppTest_Query_FromVariablesProviderResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> Option<i32> { ctx.get_object_value().get_intermediary_or_throw() }
}

pub struct InterfaceTypesFeatureAppTest_Query_FromVariablesProviderResolver_InterfaceTypeVars {

}

impl InterfaceTypesFeatureAppTest_Query_FromVariablesProviderResolver_InterfaceTypeVars {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn provide(&self, context: VariablesProviderContext<Arguments>) -> HashMap<String, Option<KotlinAny>> { map_of(todo!("translate BinaryExpression at Kotlin line 31")) }
}

pub struct InterfaceTypesFeatureAppTest_Query_IntermediaryResolver {

}

impl InterfaceTypesFeatureAppTest_Query_IntermediaryResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> i32 { ctx.arguments.arg }
}

pub struct InterfaceTypesFeatureAppTest_Query_FromArgumentFieldResolver {

}

impl InterfaceTypesFeatureAppTest_Query_FromArgumentFieldResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> i32 { ctx.arguments.arg }
}
