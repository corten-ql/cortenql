// Draft only. Source core/tenant/runtime/src/testFixtures/kotlin/viaduct/tenant/runtime/execution/backingdata/BackingDataContractTest.kt
use std::collections::{HashMap, HashSet};
use vd_tenant_api::tests::test_schema::TestSchema;
use crate::tests::kotlin_feature_app_test_contract_base::KotlinFeatureAppTestContractBase;

// Kotlin line 8
#[derive(Debug, Clone, PartialEq)]
pub struct BackingDataContractTest {

}

impl BackingDataContractTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn backing_data_is_resolved_and_available_to_other_resolvers(&self) {
        execute(todo!("translate StringTemplateExpression at Kotlin line 46").trim_indent()).todo!("translate CallExpression at Kotlin line 54");
    }

    pub fn direct_backing_data_field_subselection_is_hidden_from_base_schema(&self) {
        execute(todo!("translate StringTemplateExpression at Kotlin line 67").trim_indent()).todo!("translate CallExpression at Kotlin line 77");
    }

    pub fn direct_backing_data_field_query_is_hidden_from_base_schema(&self) {
        execute(todo!("translate StringTemplateExpression at Kotlin line 99").trim_indent()).todo!("translate CallExpression at Kotlin line 106");
    }
}
