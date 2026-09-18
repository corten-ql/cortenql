// Draft only. Source core/tenant/runtime/src/testFixtures/kotlin/viaduct/tenant/runtime/execution/defaultnoderesolver/DefaultQueryNodeResolverContractTest.kt
use std::collections::{HashMap, HashSet};
use vd_tenant_api::tests::test_schema::TestSchema;
use crate::tests::kotlin_feature_app_test_contract_base::KotlinFeatureAppTestContractBase;
use vd_service_api::global_id_codec_default::GlobalIDCodecDefault;

// Kotlin line 9
pub struct DefaultQueryNodeResolverContractTest {
    codec: Inferred,
}

impl DefaultQueryNodeResolverContractTest {
    pub fn new() -> Self {
        Self { codec: GlobalIDCodecDefault }
    }

    pub fn test_user_global_id(&self, internal_id: String) -> String { self.codec.serialize("TestUser".to_owned(), internal_id) }

    pub fn query_node_has_a_built_in_resolver_by_default(&self) {
        let generated_id = test_user_global_id("123".to_owned());
        execute(todo!("translate StringTemplateExpression at Kotlin line 37").trim_indent()).todo!("translate CallExpression at Kotlin line 47");
    }

    pub fn query_nodes_has_a_built_in_resolver_by_default(&self) {
        let generated_id = test_user_global_id("123".to_owned());
        execute(todo!("translate StringTemplateExpression at Kotlin line 61").trim_indent()).todo!("translate CallExpression at Kotlin line 71");
    }
}
