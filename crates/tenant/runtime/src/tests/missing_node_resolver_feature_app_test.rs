// Draft only. Source core/tenant/runtime/src/test/kotlin/viaduct/tenant/runtime/execution/missingresolver/node/MissingNodeResolverFeatureAppTest.kt
use std::collections::{HashMap, HashSet};
use vd_tenant_api::resolver::Resolver;

// Kotlin line 8
pub struct MissingNodeResolverFeatureAppTest {

}

impl MissingNodeResolverFeatureAppTest {
    pub fn new() -> Self {
        Self {  }
    }
}

pub struct MissingNodeResolverFeatureAppTest_WidgetQueryResolver {

}

impl MissingNodeResolverFeatureAppTest_WidgetQueryResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> Widget {
        let global_id = ctx.global_id_for(Widget::reflection, ctx.arguments.id);
        return ctx.ref_(global_id);
    }
}
