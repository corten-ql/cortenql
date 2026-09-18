// Draft only. Source core/tenant/runtime/src/testFixtures/kotlin/viaduct/tenant/runtime/execution/invalidfragment/objectfragment/InvalidObjectFragmentContractTest.kt
use std::collections::{HashMap, HashSet};
use vd_tenant_api::tests::test_schema::TestSchema;
use crate::tests::kotlin_feature_app_test_contract_base::KotlinFeatureAppTestContractBase;
use vd_engine_api::graph_ql_build_error::GraphQLBuildError;

// Kotlin line 9
pub struct InvalidObjectFragmentContractTest {

}

impl InvalidObjectFragmentContractTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn invalid_resolver_does_not_cause_a_guice_exception(&self) {
        let mut ex: Option<KotlinError> = None;
        todo!("translate TryExpression at Kotlin line 31");
        assert!(todo!("translate IsExpression at Kotlin line 36"));
    }
}
