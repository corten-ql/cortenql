// Draft only. Source core/tenant/runtime/src/test/kotlin/viaduct/tenant/runtime/execution/variables/bootstrap/oneofviolation/TempOneOfViolationFeatureAppTest.kt
use std::collections::{HashMap, HashSet};
use vd_tenant_api::variables_provider_context::VariablesProviderContext;
use vd_tenant_api::resolver::Resolver;
use vd_tenant_api::variables::Variables;
use vd_tenant_api::variables_provider::VariablesProvider;
use vd_tenant_api::arguments::Arguments;

// Kotlin line 12
pub struct TempOneOfViolationFeatureAppTest {

}

impl TempOneOfViolationFeatureAppTest {
    pub fn new() -> Self {
        Self {  }
    }
}

pub struct TempOneOfViolationFeatureAppTest_Query_FromVariablesProviderResolver {

}

impl TempOneOfViolationFeatureAppTest_Query_FromVariablesProviderResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> Option<String> { ctx.get_object_value().get_intermediary_or_throw() }
}

pub struct TempOneOfViolationFeatureAppTest_Query_FromVariablesProviderResolver_OneOfViolationVars {

}

impl TempOneOfViolationFeatureAppTest_Query_FromVariablesProviderResolver_OneOfViolationVars {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn provide(&self, context: VariablesProviderContext<Arguments>) -> HashMap<String, Option<KotlinAny>> { map_of(todo!("translate BinaryExpression at Kotlin line 31")) }
}

pub struct TempOneOfViolationFeatureAppTest_Query_IntermediaryResolver {

}

impl TempOneOfViolationFeatureAppTest_Query_IntermediaryResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> String { ctx.arguments.arg.to_string() }
}

pub struct TempOneOfViolationFeatureAppTest_Query_FromArgumentFieldResolver {

}

impl TempOneOfViolationFeatureAppTest_Query_FromArgumentFieldResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> String { ctx.arguments.arg.to_string() }
}

pub struct TempOneOfViolationFeatureAppTest_Query_FromBuilderTwoKeysOneNullResolver {

}

impl TempOneOfViolationFeatureAppTest_Query_FromBuilderTwoKeysOneNullResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> Option<String> { ctx.get_object_value().get_intermediary_or_throw() }
}

pub struct TempOneOfViolationFeatureAppTest_Query_FromBuilderTwoKeysOneNullResolver_TwoKeysOneNullVars {

}

impl TempOneOfViolationFeatureAppTest_Query_FromBuilderTwoKeysOneNullResolver_TwoKeysOneNullVars {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn provide(&self, context: VariablesProviderContext<Arguments>) -> HashMap<String, Option<KotlinAny>> { map_of(todo!("translate BinaryExpression at Kotlin line 65")) }
}

pub struct TempOneOfViolationFeatureAppTest_Query_FromBuilderSingleNullKeyResolver {

}

impl TempOneOfViolationFeatureAppTest_Query_FromBuilderSingleNullKeyResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> Option<String> { ctx.get_object_value().get_intermediary_or_throw() }
}

pub struct TempOneOfViolationFeatureAppTest_Query_FromBuilderSingleNullKeyResolver_SingleNullKeyVars {

}

impl TempOneOfViolationFeatureAppTest_Query_FromBuilderSingleNullKeyResolver_SingleNullKeyVars {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn provide(&self, context: VariablesProviderContext<Arguments>) -> HashMap<String, Option<KotlinAny>> { map_of(todo!("translate BinaryExpression at Kotlin line 88")) }
}
