// Draft only. Source core/tenant/runtime/src/testFixtures/kotlin/viaduct/tenant/runtime/execution/noderesolver/NodeResolverContractTest.kt
use std::collections::{HashMap, HashSet};
use vd_tenant_api::tests::test_schema::TestSchema;
use crate::tests::kotlin_feature_app_test_contract_base::KotlinFeatureAppTestContractBase;
use vd_service_api::global_id_codec_default::GlobalIDCodecDefault;

// Kotlin line 11
pub struct NodeResolverContractTest {
    codec: Inferred,
}

impl NodeResolverContractTest {
    pub fn new() -> Self {
        Self { codec: GlobalIDCodecDefault }
    }

    pub fn node_obj_global_id(&self, internal_id: String) -> String { self.codec.serialize("NodeObj".to_owned(), internal_id) }

    pub fn resolver_returns_the_new_global_id_structured_type_not_the_old_string_alias(&self) {
        let generated_id = node_obj_global_id("tenant1".to_owned());
        execute(todo!("translate StringTemplateExpression at Kotlin line 55").trim_indent()).todo!("translate CallExpression at Kotlin line 63");
    }

    pub fn resolver_returns_a_node_reference(&self) {
        let generated_id = node_obj_global_id("tenant1".to_owned());
        execute(todo!("translate StringTemplateExpression at Kotlin line 78").trim_indent()).todo!("translate CallExpression at Kotlin line 86");
    }

    pub fn accessing_non_id_field_on_unresolved_node_reference_surfaces_as_a_field_error(&self) {
        let result = execute(todo!("translate StringTemplateExpression at Kotlin line 99").trim_indent());
        assert_eq!(1, result.errors.len());
        let error = result.errors.single();
        assert!(error.message.contains("Attempted to access field".to_owned()) || error.message.contains("only id can be accessed on an unresolved Node reference".to_owned()) || error.message.contains("cannot be accessed on an unresolved Node reference".to_owned()), todo!("translate StringTemplateExpression at Kotlin line 113"));
    }

    pub fn resolver_returns_a_nested_node_reference(&self) {
        let generated_id = node_obj_global_id("nestedNode".to_owned());
        execute(todo!("translate StringTemplateExpression at Kotlin line 122").trim_indent()).todo!("translate CallExpression at Kotlin line 132");
    }
}
