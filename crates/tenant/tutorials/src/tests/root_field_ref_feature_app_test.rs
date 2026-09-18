// Draft only. Source core/tenant/tutorials/src/test/kotlin/viaduct/tenant/tutorial13/RootFieldRefFeatureAppTest.kt
use std::collections::{HashMap, HashSet};
use vd_tenant_api::base_field_execution_context::Caller;
use vd_tenant_api::resolver::Resolver;
use vd_shared_apiannotations::experimental_api::ExperimentalApi;

// Kotlin line 18
pub struct RootFieldRefFeatureAppTest {
    captured_caller: Option<Caller>,
}

impl RootFieldRefFeatureAppTest {
    pub fn new() -> Self {
        Self { captured_caller: None }
    }

    pub fn guice_modules(&self) -> Vec<Module> { vec![todo!("translate ObjectLiteralExpression at Kotlin line 26")] }

    pub fn generated_root_field_reference_resolves_through_namespace_types(&self) {
        execute(todo!("translate StringTemplateExpression at Kotlin line 81")).todo!("translate CallExpression at Kotlin line 82");
        assert_eq!(Caller::new(None, "Query".to_owned(), "product".to_owned()), self.captured_caller);
    }

    pub fn generated_root_field_reference_forwards_arguments(&self) {
        execute(todo!("translate StringTemplateExpression at Kotlin line 103")).todo!("translate CallExpression at Kotlin line 104");
    }
}

pub struct RootFieldRefFeatureAppTest_productFactoryCreateResolver {
    test: RootFieldRefFeatureAppTest,
}

impl RootFieldRefFeatureAppTest_productFactoryCreateResolver {
    pub fn new(test: RootFieldRefFeatureAppTest) -> Self {
        Self { test }
    }

    pub async fn resolve(&self, ctx: Context) -> Option<Product> {
        self.test.captured_caller = ctx.caller;
        return Product::todo!("translate CallExpression at Kotlin line 41");
    }
}

pub struct RootFieldRefFeatureAppTest_productFactoryCreateWithArgumentsResolver {

}

impl RootFieldRefFeatureAppTest_productFactoryCreateWithArgumentsResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> Option<Product> {
        return Product::todo!("translate CallExpression at Kotlin line 63");
    }
}

pub struct RootFieldRefFeatureAppTest_productResolver {

}

impl RootFieldRefFeatureAppTest_productResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> Option<Product> {
        return ctx.ref_(ProductFactory::create());
    }
}
