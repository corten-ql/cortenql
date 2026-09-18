// Draft only. Source core/tenant/runtime/src/testFixtures/kotlin/viaduct/tenant/runtime/execution/mapping/MappingContractTest.kt
use std::collections::{HashMap, HashSet};
use vd_tenant_api::tests::test_schema::TestSchema;
use crate::tests::kotlin_feature_app_test_contract_base::KotlinFeatureAppTestContractBase;

// Kotlin line 8
#[derive(Debug, Clone, PartialEq)]
pub struct MappingContractTest {

}

impl MappingContractTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn sync_grt_to_json_converts_synchronous_output_values(&self) {
        execute("{ syncGrtToJson }".to_owned()).todo!("translate CallExpression at Kotlin line 47");
    }

    pub fn input_json_to_grt_converts_synchronous_input_values(&self) {
        execute(todo!("translate StringTemplateExpression at Kotlin line 57").trim_indent(), map_of(todo!("translate BinaryExpression at Kotlin line 67"))).todo!("translate CallExpression at Kotlin line 68");
    }
}
