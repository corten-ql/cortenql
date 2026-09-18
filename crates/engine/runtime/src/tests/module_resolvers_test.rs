// Draft only. Source core/engine/runtime/src/test/kotlin/viaduct/engine/runtime/tenantloading/ModuleResolversTest.kt
use std::collections::{HashMap, HashSet};
use vd_shared_bootstrap::execution_registry::ExecutionRegistryConfigFile;
use vd_shared_bootstrap::execution_registry::FieldEntryConfig;
use vd_shared_bootstrap::execution_registry::NodeEntryConfig;
use vd_engine_api::engine_schema::EngineSchema;
use vd_engine_api::tests::mocks::MockSchema;
use vd_engine_api::executor_factory::ExecutorFactory;
use vd_engine_api::field_resolver_executor::FieldResolverExecutor;
use vd_engine_api::node_resolver_executor::NodeResolverExecutor;

// Kotlin line 14
pub struct ModuleResolversTest {
    schema: Inferred,
    mock_field_executor: FieldResolverExecutor,
    mock_node_executor: NodeResolverExecutor,
    factory: ExecutorFactory,
}

impl ModuleResolversTest {
    pub fn new() -> Self {
        Self { schema: MockSchema::mk(todo!("translate StringTemplateExpression at Kotlin line 16").trim_indent()), mock_field_executor: mockk(), mock_node_executor: mockk(), factory: todo!("translate ObjectLiteralExpression at Kotlin line 33") }
    }

    fn field_entry(&self, type_name: String, field_name: String) -> Inferred { FieldEntryConfig::new(type_name, field_name, false, false, format!("{}.{}", type_name, field_name), map_of(todo!("translate BinaryExpression at Kotlin line 55"), todo!("translate BinaryExpression at Kotlin line 56"), todo!("translate BinaryExpression at Kotlin line 57"))) }

    fn node_entry(&self, type_name: String) -> Inferred { NodeEntryConfig::new(type_name, false, false, type_name, map_of(todo!("translate BinaryExpression at Kotlin line 68"), todo!("translate BinaryExpression at Kotlin line 69"))) }

    fn bootstrapper(&self, registry: ExecutionRegistryConfigFile) -> Inferred { ModuleResolvers::new(registry, self.factory) }

    pub fn field_resolver_executors_duplicate_entries_for_schema_removed_field_are_silently_dropped(&self) {
        let registry = ExecutionRegistryConfigFile::new("1".to_owned(), "".to_owned(), vec![field_entry("RemovedType".to_owned(), "removedField".to_owned()), field_entry("RemovedType".to_owned(), "removedField".to_owned())]);
        let executors = bootstrapper(registry).field_resolver_executors(self.schema).to_list();
        assert(executors.is_empty());
    }

    pub fn node_resolver_executors_duplicate_entries_for_schema_removed_node_are_silently_dropped(&self) {
        let registry = ExecutionRegistryConfigFile::new("1".to_owned(), "".to_owned(), vec![node_entry("RemovedNode".to_owned()), node_entry("RemovedNode".to_owned())]);
        let executors = bootstrapper(registry).node_resolver_executors(self.schema).to_list();
        assert(executors.is_empty());
    }

    pub fn field_resolver_executors_valid_entry_is_delegated_to_factory(&self) {
        let registry = ExecutionRegistryConfigFile::new("1".to_owned(), "".to_owned(), vec![field_entry("TestType".to_owned(), "aField".to_owned())]);
        let executors = bootstrapper(registry).field_resolver_executors(self.schema).to_list();
        assert(executors.len() == 1);
        assert(todo!("translate BinaryExpression at Kotlin line 116"));
    }

    pub fn node_resolver_executors_valid_entry_is_delegated_to_factory(&self) {
        let registry = ExecutionRegistryConfigFile::new("1".to_owned(), "".to_owned(), vec![node_entry("TestNode".to_owned())]);
        let executors = bootstrapper(registry).node_resolver_executors(self.schema).to_list();
        assert(executors.len() == 1);
        assert(todo!("translate BinaryExpression at Kotlin line 128"));
    }
}
