// Draft only. Source core/engine/api/src/testFixtures/kotlin/viaduct/engine/api/mocks/MockExecutors.kt
use std::collections::{HashMap, HashSet};
use vd_shared_bootstrap::execution_registry::ExecutionRegistryConfigFile;
use vd_shared_bootstrap::execution_registry::FieldEntryConfig;
use vd_shared_bootstrap::execution_registry::NodeEntryConfig;
use crate::coordinate::Coordinate;
use crate::engine_schema::EngineSchema;
use crate::module_config_source::ModuleConfigSource;
use crate::executor_factory::ExecutorFactory;
use crate::field_resolver_executor::FieldResolverExecutor;
use crate::node_resolver_executor::NodeResolverExecutor;
use vd_service_api::code_injector::CodeInjector;
use vd_service_api::input_stream_source::InputStreamSource;
use vd_service_api::tenant_module_injector_factory::TenantModuleInjectorFactory;

// Kotlin line 17
pub struct MockExecutorRegistry {
    pub field_resolver_executors: Vec<(Coordinate, FieldResolverExecutor)>,
    pub node_resolver_executors: Vec<(String, NodeResolverExecutor)>,
    pub fields: Inferred,
    pub nodes: Inferred,
}

impl MockExecutorRegistry {
    pub fn new(field_resolver_executors: Vec<(Coordinate, FieldResolverExecutor)>, node_resolver_executors: Vec<(String, NodeResolverExecutor)>) -> Self {
        Self { field_resolver_executors, node_resolver_executors, fields: field_resolver_executors.to_map(), nodes: node_resolver_executors.to_map() }
    }

    pub fn field_executor(&self, coordinate: Coordinate) -> FieldResolverExecutor { require_not_null(self.fields[coordinate]) }

    pub fn node_executor(&self, type_name: String) -> NodeResolverExecutor { require_not_null(self.nodes[type_name]) }
}

// Kotlin line 30
pub fn mock_module_config_source(tenant_name: String, registry: MockExecutorRegistry) -> ModuleConfigSource {
    let config = ExecutionRegistryConfigFile::new("1".to_owned(), todo!("translate ClassLiteralExpression at Kotlin line 37").java.name, tenant_name, "mock".to_owned(), registry.fields.todo!("translate CallExpression at Kotlin line 40"), registry.nodes.todo!("translate CallExpression at Kotlin line 50"));
    return ModuleConfigSource::from(InputStreamSource::from_string(ExecutionRegistryConfigFile::to_json(config), tenant_name));
}

// Kotlin line 68
pub struct MockExecutorCodeInjector {
    registry: MockExecutorRegistry,
}

impl MockExecutorCodeInjector {
    pub fn new(registry: MockExecutorRegistry) -> Self {
        Self { registry }
    }

    pub fn get_provider<T>(&self, clazz: Class<T>) -> Provider<T> { if clazz == todo!("translate ClassLiteralExpression at Kotlin line 73").java {
        todo!("translate CallExpression at Kotlin line 74");
    } else {
        CodeInjector::naive::get_provider(clazz);
    } }

    pub async fn bootstrap(&self, tenant_name: String, tenant_bootstrap_class: Option<Class<KotlinAny>>) -> CodeInjector { self }
}

// Kotlin line 85
pub struct MockExecutorFactory {
    pub code_injector: CodeInjector,
    pub registry: ExecutionRegistryConfigFile,
    mock_executor_registry: Inferred,
}

impl MockExecutorFactory {
    pub fn new(code_injector: CodeInjector, registry: ExecutionRegistryConfigFile) -> Self {
        Self { code_injector, registry, mock_executor_registry: code_injector.get_provider(todo!("translate ClassLiteralExpression at Kotlin line 90").java).get() }
    }

    pub fn create_field_resolver_executor(&self, config_data: FieldEntryConfig, schema: EngineSchema) -> FieldResolverExecutor { self.mock_executor_registry.field_executor(todo!("translate BinaryExpression at Kotlin line 95")) }

    pub fn create_node_resolver_executor(&self, config_data: NodeEntryConfig, schema: EngineSchema) -> NodeResolverExecutor { self.mock_executor_registry.node_executor(config_data.type_name) }
}
