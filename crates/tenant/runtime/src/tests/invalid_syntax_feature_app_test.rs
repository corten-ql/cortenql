// Draft only. Source core/tenant/runtime/src/test/kotlin/viaduct/tenant/runtime/execution/variables/bootstrap/invalidsyntax/InvalidSyntaxFeatureAppTest.kt
use std::collections::{HashMap, HashSet};
use vd_tenant_api::variables_provider_context::VariablesProviderContext;
use vd_tenant_api::resolver::Resolver;
use vd_tenant_api::variables::Variables;
use vd_tenant_api::variables_provider::VariablesProvider;
use vd_tenant_api::arguments::Arguments;

// Kotlin line 12
pub struct InvalidSyntaxFeatureAppTest {

}

impl InvalidSyntaxFeatureAppTest {
    pub fn new() -> Self {
        Self {  }
    }
}

pub struct InvalidSyntaxFeatureAppTest_Query_FromVariablesProviderResolver {

}

impl InvalidSyntaxFeatureAppTest_Query_FromVariablesProviderResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> Inferred { ctx.get_object_value().get_intermediary_or_throw() }
}

pub struct InvalidSyntaxFeatureAppTest_Query_FromVariablesProviderResolver_InvalidSyntaxVars {

}

impl InvalidSyntaxFeatureAppTest_Query_FromVariablesProviderResolver_InvalidSyntaxVars {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn provide(&self, context: VariablesProviderContext<Arguments>) -> HashMap<String, Option<KotlinAny>> { map_of(todo!("translate BinaryExpression at Kotlin line 30")) }
}

pub struct InvalidSyntaxFeatureAppTest_Query_IntermediaryResolver {

}

impl InvalidSyntaxFeatureAppTest_Query_IntermediaryResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> i32 { ctx.arguments.arg }
}

pub struct InvalidSyntaxFeatureAppTest_Query_FromArgumentFieldResolver {

}

impl InvalidSyntaxFeatureAppTest_Query_FromArgumentFieldResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> i32 { ctx.arguments.arg }
}
