// Draft only. Source core/service/runtime/src/main/kotlin/viaduct/service/runtime/builtinresolvers/QueryNodeExecutorFactory.kt
use std::collections::{HashMap, HashSet};
use vd_shared_bootstrap::execution_registry::ExecutionRegistryConfigFile;
use vd_shared_bootstrap::execution_registry::FieldEntryConfig;
use vd_shared_bootstrap::execution_registry::NodeEntryConfig;
use vd_engine_api::engine_execution_context::EngineExecutionContext;
use vd_engine_api::engine_schema::EngineSchema;
use vd_engine_api::node_reference::NodeReference;
use vd_engine_api::required_selection_set::RequiredSelectionSet;
use vd_engine_api::resolver_metadata::ResolverMetadata;
use vd_engine_api::resolver_metadata::ResolverType;
use vd_engine_api::resolver_instrumentation_context::ResolverInstrumentationContext;
use vd_engine_api::executor_factory::ExecutorFactory;
use vd_engine_api::field_resolver_executor::FieldResolverExecutor;
use vd_engine_api::node_resolver_executor::NodeResolverExecutor;
use vd_service_api::code_injector::CodeInjector;

// Kotlin line 18
pub struct QueryNodeExecutorFactory {
    pub code_injector: CodeInjector,
    pub registry: ExecutionRegistryConfigFile,
}

impl QueryNodeExecutorFactory {
    pub fn new(code_injector: CodeInjector, registry: ExecutionRegistryConfigFile) -> Self {
        Self { code_injector, registry }
    }

    pub fn create_field_resolver_executor(&self, config_data: FieldEntryConfig, schema: EngineSchema) -> FieldResolverExecutor { todo!("translate WhenExpression at Kotlin line 48") }

    pub fn create_node_resolver_executor(&self, config_data: NodeEntryConfig, schema: EngineSchema) -> NodeResolverExecutor { todo!("map exception to Result at Kotlin line 59") }
}

pub struct QueryNodeExecutorFactory_Companion {
    pub query_node_resolver: Inferred,
    pub query_nodes_resolver: Inferred,
}

impl QueryNodeExecutorFactory_Companion {
    pub fn new() -> Self {
        Self { query_node_resolver: todo!("translate ObjectLiteralExpression at Kotlin line 63"), query_nodes_resolver: todo!("translate ObjectLiteralExpression at Kotlin line 90") }
    }

    fn resolve_node_by_global_id(&self, global_id: Option<KotlinAny>, context: EngineExecutionContext) -> NodeReference {
        todo!("translate CallExpression at Kotlin line 124");
        todo!("translate DestructuringDeclaration at Kotlin line 125");
        let graph_ql_object_type = context.full_schema.schema.get_object_type(type_name);
        todo!("translate CallExpression at Kotlin line 128");
        let implements_node = graph_ql_object_type.interfaces.todo!("translate CallExpression at Kotlin line 130");
        todo!("translate CallExpression at Kotlin line 131");
        return context.create_node_reference(global_id, graph_ql_object_type);
    }
}
