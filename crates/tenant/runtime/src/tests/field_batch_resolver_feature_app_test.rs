// Draft only. Source core/tenant/runtime/src/test/kotlin/viaduct/tenant/runtime/execution/batchresolver/fieldresolver/FieldBatchResolverFeatureAppTest.kt
use std::collections::{HashMap, HashSet};
use vd_tenant_api::field_value::FieldValue;
use vd_tenant_api::resolver::Resolver;
use vd_shared_errors::exceptions::TenantUsageException;

// Kotlin line 11
pub struct FieldBatchResolverFeatureAppTest {

}

impl FieldBatchResolverFeatureAppTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn set_batched_field_should_return_tenant_exception(&self, enabled: bool) {
        Item_BatchedFieldResolver::should_return_tenant_exception = enabled;
    }
}

pub struct FieldBatchResolverFeatureAppTest_Query_ItemsResolver {

}

impl FieldBatchResolverFeatureAppTest_Query_ItemsResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> Vec<Item> {
        let count = ctx.arguments.count.unwrap_or_else(|| 2);
        return (1 ..= count).todo!("translate CallExpression at Kotlin line 20");
    }
}

pub struct FieldBatchResolverFeatureAppTest_Item_BatchedFieldResolver {

}

impl FieldBatchResolverFeatureAppTest_Item_BatchedFieldResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn batch_resolve(&self, contexts: Vec<Context>) -> Vec<FieldValue<String>> {
        return contexts.todo!("translate CallExpression at Kotlin line 37");
    }
}

pub struct FieldBatchResolverFeatureAppTest_Item_BatchedFieldResolver_Companion {
    pub should_return_tenant_exception: bool,
}

impl FieldBatchResolverFeatureAppTest_Item_BatchedFieldResolver_Companion {
    pub fn new() -> Self {
        Self { should_return_tenant_exception: false }
    }
}

pub struct FieldBatchResolverFeatureAppTest_Item_ListFieldResolver {

}

impl FieldBatchResolverFeatureAppTest_Item_ListFieldResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn batch_resolve(&self, contexts: Vec<Context>) -> Vec<FieldValue<Vec<Item>>> {
        return contexts.todo!("translate CallExpression at Kotlin line 53");
    }
}
