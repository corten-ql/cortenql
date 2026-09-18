// Draft only. Source core/tenant/runtime/src/test/kotlin/viaduct/tenant/runtime/execution/missingresolver/field/MissingFieldResolverFeatureAppTest.kt
use std::collections::{HashMap, HashSet};
use vd_tenant_api::resolver::Resolver;

// Kotlin line 8
pub struct MissingFieldResolverFeatureAppTest {

}

impl MissingFieldResolverFeatureAppTest {
    pub fn new() -> Self {
        Self {  }
    }
}

pub struct MissingFieldResolverFeatureAppTest_ImplementedResolver {

}

impl MissingFieldResolverFeatureAppTest_ImplementedResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> String { "present".to_owned() }
}
