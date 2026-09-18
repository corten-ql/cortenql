// Draft only. Source core/tenant/runtime/src/testFixtures/kotlin/viaduct/tenant/runtime/execution/filebased/FileBasedBootstrapContractTest.kt
use std::collections::{HashMap, HashSet};
use vd_tenant_api::tests::test_schema::TestSchema;
use crate::tests::kotlin_feature_app_test_contract_base::KotlinFeatureAppTestContractBase;
use vd_service_api::global_id_codec_default::GlobalIDCodecDefault;

// Kotlin line 9
pub struct FileBasedBootstrapContractTest {
    codec: Inferred,
}

impl FileBasedBootstrapContractTest {
    pub fn new() -> Self {
        Self { codec: GlobalIDCodecDefault }
    }

    pub fn item_global_id(&self, internal_id: String) -> String { self.codec.serialize("Item".to_owned(), internal_id) }

    pub fn node_resolver_loaded_from_classpath_registry_resolves_via_built_in_node_query(&self) {
        let global_id = item_global_id("item-1".to_owned());
        execute(todo!("translate StringTemplateExpression at Kotlin line 34").trim_indent()).todo!("translate CallExpression at Kotlin line 44");
    }

    pub fn multiple_field_resolvers_on_the_same_type_are_all_loaded_from_classpath_registry(&self) {
        let global_id = item_global_id("item-2".to_owned());
        execute(todo!("translate StringTemplateExpression at Kotlin line 58").trim_indent()).todo!("translate CallExpression at Kotlin line 67");
    }

    pub fn variable_binding_on_query_value_fragment_only_resolver_is_preserved_in_classpath_registry(&self) {
        execute(todo!("translate StringTemplateExpression at Kotlin line 81").trim_indent()).todo!("translate CallExpression at Kotlin line 88");
    }

    pub fn variables_provider_nested_class_is_detected_from_classpath_registry_and_supplies_variables_at_runtime(&self) {
        execute(todo!("translate StringTemplateExpression at Kotlin line 100").trim_indent()).todo!("translate CallExpression at Kotlin line 105");
    }
}
