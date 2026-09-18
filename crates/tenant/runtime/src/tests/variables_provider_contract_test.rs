// Draft only. Source core/tenant/runtime/src/testFixtures/kotlin/viaduct/tenant/runtime/execution/variables/trivial/VariablesProviderContractTest.kt
use std::collections::{HashMap, HashSet};
use vd_tenant_api::tests::test_schema::TestSchema;
use crate::tests::kotlin_feature_app_test_contract_base::KotlinFeatureAppTestContractBase;

// Kotlin line 8
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VariablesProviderContractTest {

}

impl VariablesProviderContractTest {
    pub fn variables_via_variables_parameter(&self) {
        execute(todo!("translate StringTemplateExpression at Kotlin line 46").trim_indent()).todo!("translate CallExpression at Kotlin line 51");
    }

    pub fn variables_via_variables_provider(&self) {
        execute("{ fromVariablesProvider }".to_owned()).todo!("translate CallExpression at Kotlin line 60");
    }

    pub fn variable_with_input_type_via_variables_provider(&self) {
        execute("{ fromVariablesProviderWithInput }".to_owned()).todo!("translate CallExpression at Kotlin line 67");
    }

    pub fn variable_with_global_id_type_via_variables_provider(&self) {
        execute("{ fromVariablesProviderWithGlobalID }".to_owned()).todo!("translate CallExpression at Kotlin line 74");
    }

    pub fn variable_with_complex_data_elements_in_a_nested_input_via_variables_provider(&self) {
        execute("{ fromVariablesProviderWithNestedComplexInput }".to_owned()).todo!("translate CallExpression at Kotlin line 81");
    }
}
