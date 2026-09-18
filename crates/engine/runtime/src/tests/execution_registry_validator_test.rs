// Draft only. Source core/engine/runtime/src/test/kotlin/viaduct/engine/runtime/tenantloading/ExecutionRegistryValidatorTest.kt
use std::collections::{HashMap, HashSet};
use vd_shared_bootstrap::execution_registry::ExecutionRegistryConfigFile;
use vd_shared_bootstrap::execution_registry::FieldEntryConfig;
use vd_shared_bootstrap::execution_registry::NodeEntryConfig;
use vd_engine_api::tenant_module_exception::TenantModuleException;

// Kotlin line 11
pub struct ExecutionRegistryValidatorTest {

}

impl ExecutionRegistryValidatorTest {
    pub fn new() -> Self {
        Self {  }
    }

    fn field_entry(&self, type_name: String, field_name: String, resolver_class: String) -> Inferred { FieldEntryConfig::new(type_name, field_name, false, false, format!("{}.{}", type_name, field_name), map_of(todo!("translate BinaryExpression at Kotlin line 22"), todo!("translate BinaryExpression at Kotlin line 22"), todo!("translate BinaryExpression at Kotlin line 22"))) }

    fn node_entry(&self, type_name: String, resolver_class: String, is_batching: bool) -> Inferred { NodeEntryConfig::new(type_name, is_batching, false, type_name, map_of(todo!("translate BinaryExpression at Kotlin line 34"), todo!("translate BinaryExpression at Kotlin line 34"))) }

    fn registry(&self, fields: Vec<FieldEntryConfig>, nodes: Vec<NodeEntryConfig>) -> Inferred { ExecutionRegistryConfigFile::new("1".to_owned(), "".to_owned(), fields, nodes) }

    pub fn no_duplicates_passes(&self) {
        todo!("translate CallExpression at Kotlin line 44");
    }

    pub fn duplicate_field_coordinate_throws_tenant_module_exception(&self) {
        let ex = todo!("translate CallExpression at Kotlin line 51");
        assert(todo!("translate PostfixExpression at Kotlin line 54").contains("Duplicate resolver for type Query and field a".to_owned()));
    }

    pub fn duplicate_field_coordinate_message_includes_resolver_class(&self) {
        let ex = todo!("translate CallExpression at Kotlin line 59");
        assert(todo!("translate PostfixExpression at Kotlin line 69").contains("com.example.Resolver".to_owned()));
        assert(todo!("translate PostfixExpression at Kotlin line 70").contains("com.example.OtherResolver".to_owned()));
    }

    pub fn same_field_name_on_different_types_is_allowed(&self) {
        todo!("translate CallExpression at Kotlin line 75");
    }

    pub fn no_duplicate_nodes_passes(&self) {
        todo!("translate CallExpression at Kotlin line 82");
    }

    pub fn duplicate_node_type_name_throws_tenant_module_exception(&self) {
        let ex = todo!("translate CallExpression at Kotlin line 89");
        assert(todo!("translate PostfixExpression at Kotlin line 92").contains("Duplicate node resolver for type TestNode".to_owned()));
    }

    pub fn duplicate_node_message_includes_resolver_class(&self) {
        let ex = todo!("translate CallExpression at Kotlin line 97");
        assert(todo!("translate PostfixExpression at Kotlin line 107").contains("com.example.NodeResolver".to_owned()));
        assert(todo!("translate PostfixExpression at Kotlin line 108").contains("com.example.OtherNodeResolver".to_owned()));
    }

    pub fn duplicate_batch_node_type_name_throws_tenant_module_exception(&self) {
        todo!("translate CallExpression at Kotlin line 113");
    }

    pub fn mixed_batch_and_non_batch_for_same_node_type_name_throws_tenant_module_exception(&self) {
        todo!("translate CallExpression at Kotlin line 127");
    }
}
