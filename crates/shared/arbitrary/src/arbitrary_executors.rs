// Draft only. Source core/shared/arbitrary/src/main/kotlin/viaduct/arbitrary/graphql/ArbitraryExecutors.kt
use std::collections::{HashMap, HashSet};
use vd_shared_bootstrap::execution_registry::ExecutionRegistryConfigFile;
use vd_shared_bootstrap::execution_registry::FieldEntryConfig;
use vd_shared_bootstrap::execution_registry::NodeEntryConfig;
use vd_engine_api::coordinate::Coordinate;
use vd_engine_api::engine_schema::EngineSchema;
use vd_engine_api::module_config_source::ModuleConfigSource;
use vd_engine_api::executor_factory::ExecutorFactory;
use vd_engine_api::field_resolver_executor::FieldResolverExecutor;
use vd_engine_api::node_resolver_executor::NodeResolverExecutor;
use vd_service_api::code_injector::CodeInjector;
use vd_service_api::input_stream_source::InputStreamSource;
use vd_service_api::tenant_module_injector_factory::TenantModuleInjectorFactory;

// Kotlin line 17
pub struct ArbitraryExecutors {
    pub field_resolver_executors: Vec<(Coordinate, FieldResolverExecutor)>,
    pub node_resolver_executors: Vec<(String, NodeResolverExecutor)>,
    fields: Inferred,
    nodes: Inferred,
}

impl ArbitraryExecutors {
    pub fn new(field_resolver_executors: Vec<(Coordinate, FieldResolverExecutor)>, node_resolver_executors: Vec<(String, NodeResolverExecutor)>) -> Self {
        Self { field_resolver_executors, node_resolver_executors, fields: field_resolver_executors.to_map(), nodes: node_resolver_executors.to_map() }
    }

    pub fn module_config_source(&self, tenant_name: String) -> ModuleConfigSource {
        let config = ExecutionRegistryConfigFile::new("1".to_owned(), todo!("translate ClassLiteralExpression at Kotlin line 33").java.name, tenant_name, "arbitrary".to_owned(), self.fields.todo!("translate CallExpression at Kotlin line 36"), self.nodes.todo!("translate CallExpression at Kotlin line 46"));
        return ModuleConfigSource::from(InputStreamSource::from_string(ExecutionRegistryConfigFile::to_json(config), tenant_name));
    }

    pub fn field_executor(&self, config: FieldEntryConfig) -> FieldResolverExecutor { require_not_null(self.fields[todo!("translate BinaryExpression at Kotlin line 64")]) }

    pub fn node_executor(&self, config: NodeEntryConfig) -> NodeResolverExecutor { require_not_null(self.nodes[config.type_name]) }
}

// Kotlin line 69
pub struct ArbitraryExecutorCodeInjector {
    executors: ArbitraryExecutors,
}

impl ArbitraryExecutorCodeInjector {
    pub fn new(executors: ArbitraryExecutors) -> Self {
        Self { executors }
    }

    pub fn get_provider<T>(&self, clazz: Class<T>) -> Provider<T> { if clazz == todo!("translate ClassLiteralExpression at Kotlin line 74").java {
        todo!("translate CallExpression at Kotlin line 75");
    } else {
        CodeInjector::naive::get_provider(clazz);
    } }

    pub async fn bootstrap(&self, tenant_name: String, tenant_bootstrap_class: Option<Class<KotlinAny>>) -> CodeInjector { self }
}

// Kotlin line 86
pub struct ArbitraryExecutorFactory {
    pub code_injector: CodeInjector,
    pub registry: ExecutionRegistryConfigFile,
    executors: Inferred,
}

impl ArbitraryExecutorFactory {
    pub fn new(code_injector: CodeInjector, registry: ExecutionRegistryConfigFile) -> Self {
        Self { code_injector, registry, executors: code_injector.get_provider(todo!("translate ClassLiteralExpression at Kotlin line 91").java).get() }
    }

    pub fn create_field_resolver_executor(&self, config_data: FieldEntryConfig, schema: EngineSchema) -> FieldResolverExecutor { self.executors.field_executor(config_data) }

    pub fn create_node_resolver_executor(&self, config_data: NodeEntryConfig, schema: EngineSchema) -> NodeResolverExecutor { self.executors.node_executor(config_data) }
}
