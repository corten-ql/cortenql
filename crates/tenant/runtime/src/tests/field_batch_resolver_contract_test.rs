// Draft only. Source core/tenant/runtime/src/testFixtures/kotlin/viaduct/tenant/runtime/execution/batchresolver/fieldresolver/FieldBatchResolverContractTest.kt
use std::collections::{HashMap, HashSet};
use vd_tenant_api::tests::test_schema::TestSchema;
use crate::tests::kotlin_feature_app_test_contract_base::KotlinFeatureAppTestContractBase;

// Kotlin line 10
pub struct FieldBatchResolverContractTest {

}

impl FieldBatchResolverContractTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn set_batched_field_should_return_tenant_exception(&self, enabled: bool) { todo!("missing body at Kotlin line 35") }

    pub fn field_batch_resolver_batches_multiple_field_requests(&self) {
        execute(todo!("translate StringTemplateExpression at Kotlin line 40").trim_indent()).todo!("translate CallExpression at Kotlin line 48");
    }

    pub fn field_batch_resolver_works_with_single_item(&self) {
        execute(todo!("translate StringTemplateExpression at Kotlin line 71").trim_indent()).todo!("translate CallExpression at Kotlin line 79");
    }

    pub fn field_batch_resolver_returns_list_of_eod(&self) {
        execute(todo!("translate StringTemplateExpression at Kotlin line 94").trim_indent()).todo!("translate CallExpression at Kotlin line 104");
    }

    pub fn field_batch_resolver_surfaces_tenant_usage_exception_from_error_field_value(&self) {
        set_batched_field_should_return_tenant_exception(true);
        todo!("translate TryExpression at Kotlin line 137");
    }
}
