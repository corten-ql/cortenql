// Draft only. Source core/tenant/runtime/src/testFixtures/kotlin/viaduct/tenant/runtime/execution/roottypes/RootTypesSchemaClauseContractTest.kt
use std::collections::{HashMap, HashSet};
use vd_tenant_api::tests::test_schema::TestSchema;
use crate::tests::kotlin_feature_app_test_contract_base::KotlinFeatureAppTestContractBase;

// Kotlin line 8
pub struct RootTypesSchemaClauseContractTest {

}

impl RootTypesSchemaClauseContractTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn query_with_custom_root_type_name_works_end_to_end(&self) {
        let result = execute(todo!("translate StringTemplateExpression at Kotlin line 46").trim_indent());
        result.todo!("translate CallExpression at Kotlin line 53");
    }

    pub fn multiple_query_fields_with_custom_root_type_name_work(&self) {
        let result = execute(todo!("translate StringTemplateExpression at Kotlin line 63").trim_indent());
        result.todo!("translate CallExpression at Kotlin line 71");
    }

    pub fn required_selections_and_subqueries_use_the_custom_query_root(&self) {
        let result = execute(todo!("translate StringTemplateExpression at Kotlin line 82").trim_indent());
        result.todo!("translate CallExpression at Kotlin line 90");
    }

    pub fn mutation_with_custom_root_type_name_works_end_to_end(&self) {
        let result = execute(todo!("translate StringTemplateExpression at Kotlin line 101").trim_indent());
        result.todo!("translate CallExpression at Kotlin line 111");
    }

    pub fn query_and_mutation_work_together_with_custom_root_type_names(&self) {
        let mutation_result = execute(todo!("translate StringTemplateExpression at Kotlin line 124").trim_indent());
        mutation_result.todo!("translate CallExpression at Kotlin line 134");
        let query_result = execute(todo!("translate StringTemplateExpression at Kotlin line 144").trim_indent());
        query_result.todo!("translate CallExpression at Kotlin line 152");
    }

    pub fn submutations_use_the_custom_mutation_root(&self) {
        let result = execute(todo!("translate StringTemplateExpression at Kotlin line 163").trim_indent());
        result.todo!("translate CallExpression at Kotlin line 173");
    }
}
