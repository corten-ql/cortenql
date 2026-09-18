// Draft only. Source core/service/runtime/src/main/kotlin/viaduct/service/runtime/builtinresolvers/NamespaceTypeExecutorFactory.kt
use std::collections::{HashMap, HashSet};
use vd_shared_bootstrap::execution_registry::ExecutionRegistryConfigFile;
use vd_shared_bootstrap::execution_registry::FieldEntryConfig;
use vd_shared_bootstrap::execution_registry::NodeEntryConfig;
use vd_engine_api::coordinate::Coordinate;
use vd_engine_api::engine_execution_context::EngineExecutionContext;
use vd_engine_api::engine_schema::EngineSchema;
use vd_engine_api::required_selection_set::RequiredSelectionSet;
use vd_engine_api::resolved_engine_object_data::ResolvedEngineObjectData;
use vd_engine_api::resolver_metadata::ResolverMetadata;
use vd_engine_api::resolver_metadata::ResolverType;
use vd_engine_api::resolver_instrumentation_context::ResolverInstrumentationContext;
use vd_engine_api::executor_factory::ExecutorFactory;
use vd_engine_api::field_resolver_executor::FieldResolverExecutor;
use vd_engine_api::node_resolver_executor::NodeResolverExecutor;
use vd_shared_graphql::default_schema_factory::DefaultSchemaFactory;
use vd_service_api::code_injector::CodeInjector;

// Kotlin line 22
pub struct NamespaceTypeExecutorFactory {
    pub code_injector: CodeInjector,
    pub registry: ExecutionRegistryConfigFile,
}

impl NamespaceTypeExecutorFactory {
    pub fn new(code_injector: CodeInjector, registry: ExecutionRegistryConfigFile) -> Self {
        Self { code_injector, registry }
    }

    pub fn create_field_resolver_executor(&self, config_data: FieldEntryConfig, schema: EngineSchema) -> FieldResolverExecutor {
        let parent = schema.schema.get_object_type(config_data.type_name).unwrap_or_else(|| todo!("map exception to Result at Kotlin line 53"));
        let field = parent.get_field_definition(config_data.field_name).unwrap_or_else(|| todo!("map exception to Result at Kotlin line 55"));
        let base_type = GraphQLTypeUtil::unwrap_all(field.type_);
        todo!("translate CallExpression at Kotlin line 59");
        return NamespaceTypeFieldResolver::new(config_data.type_name, config_data.field_name, base_type);
    }

    pub fn create_node_resolver_executor(&self, config_data: NodeEntryConfig, schema: EngineSchema) -> NodeResolverExecutor { todo!("map exception to Result at Kotlin line 68") }
}

// Kotlin line 71
pub fn namespace_field_coordinates(schema: EngineSchema) -> Vec<Coordinate> { todo!("translate CallExpression at Kotlin line 79") }

// Kotlin line 86
fn walk_namespace_fields(parent: GraphQLObjectType, result: Vec<Coordinate>, visited: HashSet<String>) {
    todo!("translate ForExpression at Kotlin line 96");
}

// Kotlin line 113
pub struct NamespaceTypeFieldResolver {
    pub parent_type_name: String,
    pub field_name: String,
    namespace_type: GraphQLObjectType,
    pub object_selection_set: Option<RequiredSelectionSet>,
    pub query_selection_set: Option<RequiredSelectionSet>,
    pub is_selective: bool,
    pub resolver_id: String,
    pub metadata: ResolverMetadata,
    pub is_batching: bool,
}

impl NamespaceTypeFieldResolver {
    pub fn new(parent_type_name: String, field_name: String, namespace_type: GraphQLObjectType) -> Self {
        Self { parent_type_name, field_name, namespace_type, object_selection_set: None, query_selection_set: None, is_selective: false, resolver_id: format!("{}.{}", parent_type_name, field_name), metadata: ResolverMetadata::for_modern("namespace-type-resolver".to_owned(), ResolverType::field), is_batching: false }
    }

    pub async fn batch_resolve(&self, selectors: Vec<Selector>, context: EngineExecutionContext, instrumentation_context: Option<ResolverInstrumentationContext>) -> HashMap<Selector, Result<Option<KotlinAny>>> {
        todo!("translate CallExpression at Kotlin line 136");
        let selector = selectors.first();
        return map_of(todo!("translate BinaryExpression at Kotlin line 139"));
    }
}
