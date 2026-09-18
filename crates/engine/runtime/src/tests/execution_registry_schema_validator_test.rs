// Draft only. Source core/engine/runtime/src/test/kotlin/viaduct/engine/runtime/tenantloading/ExecutionRegistrySchemaValidatorTest.kt
use std::collections::{HashMap, HashSet};
use vd_shared_bootstrap::execution_registry::FieldEntryConfig;
use vd_shared_bootstrap::execution_registry::NodeEntryConfig;
use vd_engine_api::tests::mocks::MockSchema;

// Kotlin line 8
pub struct ExecutionRegistrySchemaValidatorTest {
    schema: Inferred,
}

impl ExecutionRegistrySchemaValidatorTest {
    pub fn new() -> Self {
        Self { schema: MockSchema::mk(todo!("translate StringTemplateExpression at Kotlin line 10").trim_indent()) }
    }

    fn field_entry(&self, type_name: String, field_name: String) -> Inferred { FieldEntryConfig::new(type_name, field_name, false, false, format!("{}.{}", type_name, field_name), map_of(todo!("translate BinaryExpression at Kotlin line 35"), todo!("translate BinaryExpression at Kotlin line 35"), todo!("translate BinaryExpression at Kotlin line 35"))) }

    fn node_entry(&self, type_name: String) -> Inferred { NodeEntryConfig::new(type_name, false, false, type_name, map_of(todo!("translate BinaryExpression at Kotlin line 44"), todo!("translate BinaryExpression at Kotlin line 44"))) }

    pub fn filter_fields_by_schema_known_field_is_kept(&self) {
        let entry = field_entry("TestType".to_owned(), "aField".to_owned());
        let result = filter_fields_by_schema(vec![entry], self.schema);
        assert(result == vec![entry]);
    }

    pub fn filter_fields_by_schema_unknown_field_is_dropped(&self) {
        let result = filter_fields_by_schema(vec![field_entry("TestType".to_owned(), "nonExistentField".to_owned())], self.schema);
        assert(result.is_empty());
    }

    pub fn filter_fields_by_schema_unknown_type_is_dropped(&self) {
        let result = filter_fields_by_schema(vec![field_entry("GhostType".to_owned(), "someField".to_owned())], self.schema);
        assert(result.is_empty());
    }

    pub fn filter_fields_by_schema_type_exists_but_is_not_an_object_type_is_dropped(&self) {
        let result = filter_fields_by_schema(vec![field_entry("TestInterface".to_owned(), "id".to_owned())], self.schema);
        assert(result.is_empty());
    }

    pub fn filter_fields_by_schema_mixed_entries_keeps_only_valid(&self) {
        let valid = field_entry("TestType".to_owned(), "aField".to_owned());
        let result = filter_fields_by_schema(vec![valid, field_entry("TestType".to_owned(), "missingField".to_owned())], self.schema);
        assert(result == vec![valid]);
    }

    pub fn filter_nodes_by_schema_node_type_implementing_node_is_kept(&self) {
        let entry = node_entry("TestNode".to_owned());
        let result = filter_nodes_by_schema(vec![entry], self.schema);
        assert(result == vec![entry]);
    }

    pub fn filter_nodes_by_schema_unknown_type_is_dropped(&self) {
        let result = filter_nodes_by_schema(vec![node_entry("GhostType".to_owned())], self.schema);
        assert(result.is_empty());
    }

    pub fn filter_nodes_by_schema_type_exists_but_is_not_an_object_type_is_dropped(&self) {
        let result = filter_nodes_by_schema(vec![node_entry("TestInterface".to_owned())], self.schema);
        assert(result.is_empty());
    }

    pub fn filter_nodes_by_schema_object_type_not_implementing_node_is_dropped(&self) {
        let result = filter_nodes_by_schema(vec![node_entry("TestType".to_owned())], self.schema);
        assert(result.is_empty());
    }

    pub fn filter_nodes_by_schema_mixed_entries_keeps_only_valid(&self) {
        let valid = node_entry("TestNode".to_owned());
        let result = filter_nodes_by_schema(vec![valid, node_entry("TestType".to_owned())], self.schema);
        assert(result == vec![valid]);
    }
}
