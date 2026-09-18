// Draft only. Source core/tenant/runtime/src/testFixtures/kotlin/viaduct/tenant/runtime/execution/syncaccess/SyncObjectValueAccessContractTest.kt
use std::collections::{HashMap, HashSet};
use vd_tenant_api::tests::test_schema::TestSchema;
use crate::tests::kotlin_feature_app_test_contract_base::KotlinFeatureAppTestContractBase;

// Kotlin line 8
pub struct SyncObjectValueAccessContractTest {

}

impl SyncObjectValueAccessContractTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn get_object_value_returns_data_from_object_value_fragment(&self) {
        execute("{ widget { xLabel } }".to_owned()).todo!("translate CallExpression at Kotlin line 84");
    }

    pub fn get_query_value_returns_data_from_query_value_fragment(&self) {
        execute("{ widget { configLabel } }".to_owned()).todo!("translate CallExpression at Kotlin line 91");
    }

    pub fn get_object_value_and_get_query_value_work_together(&self) {
        execute("{ widget { combined } }".to_owned()).todo!("translate CallExpression at Kotlin line 98");
    }

    pub fn get_object_value_with_nested_object_access(&self) {
        execute("{ container { label } }".to_owned()).todo!("translate CallExpression at Kotlin line 105");
    }

    pub fn get_object_value_with_parent_field_accesses_already_fetched_parent_fields(&self) {
        execute("{ company { companyName user { parentCompanyName } } }".to_owned()).todo!("translate CallExpression at Kotlin line 112");
    }

    pub fn get_object_value_with_parent_field_fetches_parent_fields_missing_from_operation(&self) {
        execute("{ company { user { parentCompanyName } } }".to_owned()).todo!("translate CallExpression at Kotlin line 124");
    }

    pub fn get_object_value_with_nested_parent_field_accesses_already_fetched_grandparent_fields(&self) {
        execute("{ organization { name company { user { parentOrganizationName } } } }".to_owned()).todo!("translate CallExpression at Kotlin line 131");
    }

    pub fn get_object_value_with_nested_parent_field_fetches_grandparent_fields_missing_from_operation(&self) {
        execute("{ organization { company { user { parentOrganizationName } } } }".to_owned()).todo!("translate CallExpression at Kotlin line 145");
    }
}
