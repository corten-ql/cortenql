// Draft only. Source core/tenant/runtime/src/testFixtures/kotlin/viaduct/tenant/runtime/execution/variables/bootstrap/oneofviolation/TempOneOfViolationContractTest.kt
use std::collections::{HashMap, HashSet};
use vd_tenant_api::tests::test_schema::TestSchema;
use crate::tests::kotlin_feature_app_test_contract_base::KotlinFeatureAppTestContractBase;

// Kotlin line 9
pub struct TempOneOfViolationContractTest {

}

impl TempOneOfViolationContractTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn oneof_violation_fails_at_runtime(&self) {
        let result = execute("query { fromVariablesProvider }".to_owned());
        assert!(todo!("translate SafeQualifiedExpression at Kotlin line 31") == true, todo!("translate StringTemplateExpression at Kotlin line 31"));
        let has_oneof_error = todo!("translate SafeQualifiedExpression at Kotlin line 33") == true;
        assert!(has_oneof_error, todo!("translate StringTemplateExpression at Kotlin line 38"));
    }

    pub fn oneof_with_exactly_one_field_resolves_without_errors(&self) {
        let result = execute(todo!("translate StringTemplateExpression at Kotlin line 43"));
        assert!(todo!("translate SafeQualifiedExpression at Kotlin line 46") != false, todo!("translate StringTemplateExpression at Kotlin line 47"));
        assert_not_null(todo!("translate SafeQualifiedExpression at Kotlin line 51"), "Expected fromArgumentField to resolve to a non-null value".to_owned());
    }

    pub fn oneof_builder_rejects_two_supplied_keys_even_when_one_value_is_null(&self) {
        assert_builder_one_of_violation("fromBuilderTwoKeysOneNull".to_owned());
    }

    pub fn oneof_builder_rejects_a_single_supplied_key_with_a_null_value(&self) {
        assert_builder_one_of_violation("fromBuilderSingleNullKey".to_owned());
    }

    fn assert_builder_one_of_violation(&self, field: String) {
        let result = execute(format!("query { {} }", field));
        assert!(todo!("translate SafeQualifiedExpression at Kotlin line 77") == true, todo!("translate StringTemplateExpression at Kotlin line 78"));
        let has_builder_oneof_error = todo!("translate SafeQualifiedExpression at Kotlin line 85") == true;
        assert!(has_builder_oneof_error, todo!("translate StringTemplateExpression at Kotlin line 91"));
    }
}
