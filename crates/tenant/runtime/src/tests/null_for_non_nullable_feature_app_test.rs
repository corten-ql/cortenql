// Draft only. Source core/tenant/runtime/src/test/kotlin/viaduct/tenant/runtime/execution/variables/bootstrap/nullfornonnullable/NullForNonNullableFeatureAppTest.kt
use std::collections::{HashMap, HashSet};
use vd_tenant_api::variables_provider_context::VariablesProviderContext;
use vd_tenant_api::resolver::Resolver;
use vd_tenant_api::variables::Variables;
use vd_tenant_api::variables_provider::VariablesProvider;
use vd_tenant_api::arguments::Arguments;

// Kotlin line 12
pub struct NullForNonNullableFeatureAppTest {

}

impl NullForNonNullableFeatureAppTest {
    pub fn new() -> Self {
        Self {  }
    }
}

pub struct NullForNonNullableFeatureAppTest_Query_FromVariablesProviderResolver {

}

impl NullForNonNullableFeatureAppTest_Query_FromVariablesProviderResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> i32 { ctx.get_object_value().get("intermediary".to_owned(), todo!("translate ClassLiteralExpression at Kotlin line 25")) }
}

pub struct NullForNonNullableFeatureAppTest_Query_FromVariablesProviderResolver_NullForNonNullableVars {

}

impl NullForNonNullableFeatureAppTest_Query_FromVariablesProviderResolver_NullForNonNullableVars {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn provide(&self, context: VariablesProviderContext<Arguments>) -> HashMap<String, Option<KotlinAny>> { map_of(todo!("translate BinaryExpression at Kotlin line 29")) }
}

pub struct NullForNonNullableFeatureAppTest_Query_IntermediaryResolver {

}

impl NullForNonNullableFeatureAppTest_Query_IntermediaryResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> i32 { ctx.arguments.arg }
}

pub struct NullForNonNullableFeatureAppTest_Query_FromArgumentFieldResolver {

}

impl NullForNonNullableFeatureAppTest_Query_FromArgumentFieldResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> i32 { ctx.arguments.arg }
}
