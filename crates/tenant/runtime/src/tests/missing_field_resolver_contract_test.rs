// Draft only. Source core/tenant/runtime/src/testFixtures/kotlin/viaduct/tenant/runtime/execution/missingresolver/field/MissingFieldResolverContractTest.kt
use std::collections::{HashMap, HashSet};
use vd_tenant_api::tests::test_schema::TestSchema;
use crate::tests::kotlin_feature_app_test_contract_base::KotlinFeatureAppTestContractBase;
use vd_engine_runtime::missing_resolver_validator::MissingResolversException;

// Kotlin line 11
pub struct MissingFieldResolverContractTest {

}

impl MissingFieldResolverContractTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn missing_field_resolver_produces_a_clear_error_message(&self) {
        let failure = todo!("translate CallExpression at Kotlin line 29");
        let exception = assert_instance_of(todo!("translate ClassLiteralExpression at Kotlin line 32").java, todo!("translate SafeQualifiedExpression at Kotlin line 32"));
        assert_eq!(vec!["Query.forgotten".to_owned()], exception.missing_field_resolvers);
        assert_eq!(vec![], exception.missing_node_resolvers);
    }
}
