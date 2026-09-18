// Draft only. Source core/tenant/runtime/src/test/kotlin/viaduct/tenant/runtime/execution/variables/bootstrap/objecttypes/ObjectTypesFeatureAppTest.kt
use std::collections::{HashMap, HashSet};
use vd_tenant_api::variables_provider_context::VariablesProviderContext;
use vd_tenant_api::resolver::Resolver;
use vd_tenant_api::variables::Variables;
use vd_tenant_api::variables_provider::VariablesProvider;
use vd_tenant_api::arguments::Arguments;

// Kotlin line 12
pub struct ObjectTypesFeatureAppTest {

}

impl ObjectTypesFeatureAppTest {
    pub fn new() -> Self {
        Self {  }
    }
}

pub struct ObjectTypesFeatureAppTest_Query_FromVariablesProviderResolver {

}

impl ObjectTypesFeatureAppTest_Query_FromVariablesProviderResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> i32 { ctx.get_object_value().get("intermediary".to_owned(), todo!("translate ClassLiteralExpression at Kotlin line 27")) }
}

pub struct ObjectTypesFeatureAppTest_Query_FromVariablesProviderResolver_ObjectTypeVars {

}

impl ObjectTypesFeatureAppTest_Query_FromVariablesProviderResolver_ObjectTypeVars {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn provide(&self, context: VariablesProviderContext<Arguments>) -> HashMap<String, Option<KotlinAny>> { map_of(todo!("translate BinaryExpression at Kotlin line 31")) }
}

pub struct ObjectTypesFeatureAppTest_Query_IntermediaryResolver {

}

impl ObjectTypesFeatureAppTest_Query_IntermediaryResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> i32 { ctx.arguments.arg }
}

pub struct ObjectTypesFeatureAppTest_Query_FromArgumentFieldResolver {

}

impl ObjectTypesFeatureAppTest_Query_FromArgumentFieldResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> i32 { ctx.arguments.arg }
}
