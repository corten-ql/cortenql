// Draft only. Source core/service/wiring/src/test/kotlin/viaduct/service/fixtures/TestQueryExecutorFactory.kt
use std::collections::{HashMap, HashSet};
use vd_shared_bootstrap::execution_registry::ExecutionRegistryConfigFile;
use vd_shared_bootstrap::execution_registry::FieldEntryConfig;
use vd_shared_bootstrap::execution_registry::NodeEntryConfig;
use vd_engine_api::engine_schema::EngineSchema;
use vd_engine_api::tests::mocks::MockFieldUnbatchedResolverExecutor;
use vd_engine_api::executor_factory::ExecutorFactory;
use vd_engine_api::field_resolver_executor::FieldResolverExecutor;
use vd_engine_api::node_resolver_executor::NodeResolverExecutor;
use vd_service_api::code_injector::CodeInjector;

// Kotlin line 13
pub struct TestQueryExecutorFactory {
    pub injector: CodeInjector,
    pub config: ExecutionRegistryConfigFile,
}

impl TestQueryExecutorFactory {
    pub fn new(injector: CodeInjector, config: ExecutionRegistryConfigFile) -> Self {
        Self { injector, config }
    }

    pub fn create_field_resolver_executor(&self, config_data: FieldEntryConfig, schema: EngineSchema) -> FieldResolverExecutor { todo!("translate CallExpression at Kotlin line 21") }

    pub fn create_node_resolver_executor(&self, config_data: NodeEntryConfig, schema: EngineSchema) -> NodeResolverExecutor { error("This fixture supplies only Query field resolvers".to_owned()) }
}
