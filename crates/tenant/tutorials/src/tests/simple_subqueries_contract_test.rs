// Draft only. Source core/tenant/tutorials/src/testFixtures/kotlin/viaduct/tenant/tutorial11/SimpleSubqueriesContractTest.kt
use std::collections::{HashMap, HashSet};
use vd_tenant_api::tests::test_schema::TestSchema;
use vd_tenant_runtime::tests::kotlin_feature_app_test_contract_base::KotlinFeatureAppTestContractBase;

// Kotlin line 6
#[derive(Debug, Clone, PartialEq)]
pub struct SimpleSubqueriesContractTest {

}

impl SimpleSubqueriesContractTest {
    pub fn new() -> Self {
        Self {  }
    }
}
