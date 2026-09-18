// Draft only. Source core/tenant/runtime/src/testFixtures/kotlin/viaduct/tenant/runtime/execution/batchresolver/tenantexceptionpassthrough/TenantExceptionWrappingContractTest.kt
use std::collections::{HashMap, HashSet};
use vd_tenant_api::tests::test_schema::TestSchema;
use crate::tests::kotlin_feature_app_test_contract_base::KotlinFeatureAppTestContractBase;
use vd_service_api::global_id_codec_default::GlobalIDCodecDefault;

// Kotlin line 11
pub struct TenantExceptionWrappingContractTest {

}

impl TenantExceptionWrappingContractTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn set_node_batch_should_return_tenant_exception(&self, enabled: bool) { todo!("missing body at Kotlin line 34") }

    pub fn set_node_batch_should_return_erroneous_field_exception(&self, enabled: bool) { todo!("missing body at Kotlin line 36") }

    pub fn tenant_usage_exception_from_node_batch_resolver_is_wrapped_as_tenant_resolver_exception(&self) {
        set_node_batch_should_return_tenant_exception(true);
        todo!("translate TryExpression at Kotlin line 41");
    }

    pub fn erroneous_field_exception_from_node_batch_resolver_propagates_field_errors_to_the_response(&self) {
        set_node_batch_should_return_erroneous_field_exception(true);
        todo!("translate TryExpression at Kotlin line 66");
    }
}
