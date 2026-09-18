// Draft only. Source core/tenant/runtime/src/testFixtures/kotlin/viaduct/tenant/runtime/execution/requiredselections/RequiredSelectionsContractTest.kt
use std::collections::{HashMap, HashSet};
use vd_tenant_api::tests::test_schema::TestSchema;
use crate::tests::kotlin_feature_app_test_contract_base::KotlinFeatureAppTestContractBase;

// Kotlin line 8
pub trait RequiredSelectionsContractTest {
    fn required_selections_use_deep_aliases_via_object_value_fragment(&self) {
        execute("{ string1 }".to_owned()).todo!("translate CallExpression at Kotlin line 51");
    }
    fn object_value_fragment_and_query_value_fragment_work_together(&self) {
        execute("{ baz { y } }".to_owned()).todo!("translate CallExpression at Kotlin line 58");
    }
    fn mutation_resolver_explicitly_queries_query_fields(&self) {
        execute("mutation { string1 }".to_owned()).todo!("translate CallExpression at Kotlin line 65");
    }
}
