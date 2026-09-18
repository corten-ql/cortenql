// Draft only. Source core/tenant/runtime/src/testFixtures/kotlin/viaduct/tenant/runtime/execution/missingresolver/disabled/ValidationCanBeDisabledContractTest.kt
use std::collections::{HashMap, HashSet};
use vd_tenant_api::tests::test_schema::TestSchema;
use crate::tests::kotlin_feature_app_test_contract_base::KotlinFeatureAppTestContractBase;

// Kotlin line 8
pub struct ValidationCanBeDisabledContractTest {

}

impl ValidationCanBeDisabledContractTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn validation_can_be_disabled_for_intentionally_incomplete_tests(&self) {
        try_build_viaduct_service();
        let result = execute("{ unimplemented }".to_owned());
        assert_not_null(result.get_data());
    }
}
