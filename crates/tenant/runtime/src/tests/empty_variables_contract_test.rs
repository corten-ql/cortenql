// Draft only. Source core/tenant/runtime/src/testFixtures/kotlin/viaduct/tenant/runtime/execution/variables/bootstrap/emptyvariables/EmptyVariablesContractTest.kt
use std::collections::{HashMap, HashSet};
use vd_tenant_api::tests::test_schema::TestSchema;
use crate::tests::kotlin_feature_app_test_contract_base::KotlinFeatureAppTestContractBase;
use vd_engine_api::graph_ql_build_error::GraphQLBuildError;

// Kotlin line 9
pub struct EmptyVariablesContractTest {

}

impl EmptyVariablesContractTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn empty_variables_string_fails_at_bootstrap_time(&self) {
        let mut ex: Option<KotlinError> = None;
        todo!("translate TryExpression at Kotlin line 22");
        todo!("translate CallExpression at Kotlin line 28");
        assert!(todo!("translate IsExpression at Kotlin line 30"), todo!("translate StringTemplateExpression at Kotlin line 30"));
    }
}
