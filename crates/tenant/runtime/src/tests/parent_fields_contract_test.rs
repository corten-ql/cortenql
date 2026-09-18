// Draft only. Source core/tenant/runtime/src/testFixtures/kotlin/viaduct/tenant/runtime/execution/parentfields/ParentFieldsContractTest.kt
use std::collections::{HashMap, HashSet};
use vd_tenant_api::tests::test_schema::TestSchema;
use crate::tests::kotlin_feature_app_test_contract_base::KotlinFeatureAppTestContractBase;

// Kotlin line 8
pub struct ParentFieldsContractTest {

}

impl ParentFieldsContractTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn child_resolvers_read_the_parent_of_each_child_field(&self) {
        let result = execute(todo!("translate StringTemplateExpression at Kotlin line 32").trim_indent());
        result.assert_json(todo!("translate StringTemplateExpression at Kotlin line 43").trim_indent());
    }
}
