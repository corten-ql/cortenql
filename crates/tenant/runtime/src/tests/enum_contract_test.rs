// Draft only. Source core/tenant/runtime/src/testFixtures/kotlin/viaduct/tenant/runtime/execution/enums/EnumContractTest.kt
use std::collections::{HashMap, HashSet};
use vd_tenant_api::tests::test_schema::TestSchema;
use crate::tests::kotlin_feature_app_test_contract_base::KotlinFeatureAppTestContractBase;

// Kotlin line 8
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EnumContractTest {

}

impl EnumContractTest {
    pub fn status_resolver_returns_enum(&self) {
        execute("{ currentStatus }".to_owned()).todo!("translate CallExpression at Kotlin line 36");
    }

    pub fn request_context_is_accessible_in_resolver(&self) {
        execute("{ statusFromRequestContext }".to_owned(), "INACTIVE".to_owned()).todo!("translate CallExpression at Kotlin line 45");
    }
}
