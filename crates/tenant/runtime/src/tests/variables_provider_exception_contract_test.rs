// Draft only. Source core/tenant/runtime/src/testFixtures/kotlin/viaduct/tenant/runtime/execution/variables/providerexception/VariablesProviderExceptionContractTest.kt
use std::collections::{HashMap, HashSet};
use vd_tenant_api::tests::test_schema::TestSchema;
use crate::tests::kotlin_feature_app_test_contract_base::KotlinFeatureAppTestContractBase;

// Kotlin line 9
pub struct VariablesProviderExceptionContractTest {

}

impl VariablesProviderExceptionContractTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn variables_provider_exception_becomes_field_error_while_rest_of_query_succeeds(&self) {
        let working_result = execute(todo!("translate StringTemplateExpression at Kotlin line 29").trim_indent());
        working_result.todo!("translate CallExpression at Kotlin line 37");
        let result = execute(todo!("translate StringTemplateExpression at Kotlin line 46").trim_indent());
        assert!(result.errors.is_not_empty(), "Expected errors but found none".to_owned());
        assert!(result.errors[0].message.contains("Variables provider failed!".to_owned()), "Expected error message to contain 'Variables provider failed!'".to_owned());
    }
}
