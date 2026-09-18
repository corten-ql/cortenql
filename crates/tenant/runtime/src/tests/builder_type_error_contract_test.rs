// Draft only. Source core/tenant/runtime/src/testFixtures/kotlin/viaduct/tenant/runtime/execution/buildertypeerror/BuilderTypeErrorContractTest.kt
use std::collections::{HashMap, HashSet};
use vd_tenant_api::tests::test_schema::TestSchema;
use crate::tests::kotlin_feature_app_test_contract_base::KotlinFeatureAppTestContractBase;

// Kotlin line 8
pub struct BuilderTypeErrorContractTest {

}

impl BuilderTypeErrorContractTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn putting_wrong_object_type_into_list_field_produces_tenant_usage_exception(&self) {
        let result = execute(todo!("translate StringTemplateExpression at Kotlin line 41").trim_indent());
        assert_eq!(1, result.errors.len());
        let extensions = result.errors[0].extensions;
        assert_eq!("viaduct.errors.TenantUsageException".to_owned(), extensions["fullyQualifiedErrorClass".to_owned()]);
        assert_eq!("container".to_owned(), extensions["fieldName".to_owned()]);
        assert_eq!("Query".to_owned(), extensions["parentType".to_owned()]);
    }
}
