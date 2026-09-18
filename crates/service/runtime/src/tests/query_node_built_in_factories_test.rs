// Draft only. Source core/service/runtime/src/test/kotlin/viaduct/service/runtime/builtinresolvers/QueryNodeBuiltInFactoriesTest.kt
use std::collections::{HashMap, HashSet};
use vd_shared_bootstrap::execution_registry::ExecutionRegistryConfigFile;
use vd_shared_bootstrap::execution_registry::FieldEntryConfig;
use vd_engine_api::engine_schema::EngineSchema;
use vd_service_api::code_injector::CodeInjector;

// Kotlin line 18
pub struct QueryNodeBuiltInFactoriesTest {
    object_mapper: Inferred,
}

impl QueryNodeBuiltInFactoriesTest {
    pub fn new() -> Self {
        Self { object_mapper: jackson_object_mapper() }
    }

    fn mk_schema(&self, sdl: String) -> EngineSchema {
        let esdl = format!("{}\ninterface Node { id: ID! }", sdl);
        return EngineSchema::new(UnExecutableSchemaGenerator::make_un_executable_schema(SchemaParser::new()::parse(esdl)));
    }

    fn test_registry(&self) -> Inferred { ExecutionRegistryConfigFile::new("1".to_owned(), todo!("translate ClassLiteralExpression at Kotlin line 29").java.name) }

    fn executor_factory(&self) -> Inferred { QueryNodeExecutorFactory::new(CodeInjector::naive, test_registry()) }

    pub fn config_factory_returns_null_when_schema_has_neither_node_nor_nodes(&self) {
        assert_null(QueryNodeModuleConfigFactory::new(mk_schema("type Query { i: Int }".to_owned()))::module_config_source());
    }

    pub fn config_factory_emits_node_and_nodes_entries_with_stable_tenant_name(&self) {
        let source = QueryNodeModuleConfigFactory::new(mk_schema("type Query { node(id: ID!): Node, nodes(ids: [ID!]!): [Node]! }".to_owned()))::module_config_source();
        assert_not_null(source);
        assert_eq!("viaduct.builtin.query_node".to_owned(), todo!("translate PostfixExpression at Kotlin line 46").tenant_name);
        let config = source.source.open_stream().todo!("translate CallExpression at Kotlin line 48");
        assert_eq!(todo!("translate ClassLiteralExpression at Kotlin line 49").java.name, config.executor_factory);
        assert_eq!("viaduct.builtin.query_node".to_owned(), config.tenant_name);
        assert_eq!(set_of(todo!("translate BinaryExpression at Kotlin line 52"), todo!("translate BinaryExpression at Kotlin line 52")), config.fields.todo!("translate CallExpression at Kotlin line 53").to_set());
    }

    pub fn config_factory_emits_only_node_when_nodes_is_absent(&self) {
        let source = QueryNodeModuleConfigFactory::new(mk_schema("type Query { node(id: ID!): Node }".to_owned()))::module_config_source();
        let config = todo!("translate PostfixExpression at Kotlin line 60").source.open_stream().todo!("translate CallExpression at Kotlin line 60");
        assert_eq!(vec![todo!("translate BinaryExpression at Kotlin line 61")], config.fields.todo!("translate CallExpression at Kotlin line 61"));
    }

    pub fn executor_factory_maps_node_and_nodes_entries_to_the_shared_resolver_singletons(&self) {
        let factory = executor_factory();
        let schema = mk_schema("type Query { node(id: ID!): Node, nodes(ids: [ID!]!): [Node]! }".to_owned());
        assert_same(QueryNodeExecutorFactory::query_node_resolver, factory.create_field_resolver_executor(field_entry("node".to_owned()), schema));
        assert_same(QueryNodeExecutorFactory::query_nodes_resolver, factory.create_field_resolver_executor(field_entry("nodes".to_owned()), schema));
    }

    pub fn executor_factory_rejects_unknown_field(&self) {
        todo!("translate CallExpression at Kotlin line 81");
    }

    pub fn executor_factory_exposes_the_grt_prefix_constructor_used_by_the_bootstrap_path(&self) {
        let ctor = todo!("translate ClassLiteralExpression at Kotlin line 90").java.get_declared_constructor(todo!("translate ClassLiteralExpression at Kotlin line 91").java, todo!("translate ClassLiteralExpression at Kotlin line 92").java, todo!("translate ClassLiteralExpression at Kotlin line 93").java);
        let factory = ctor.new_instance(CodeInjector::naive, "com.example.grt".to_owned(), test_registry());
        assert_same(QueryNodeExecutorFactory::query_node_resolver, factory.create_field_resolver_executor(field_entry("node".to_owned()), mk_schema("type Query { node(id: ID!): Node }".to_owned())));
    }

    fn field_entry(&self, field_name: String) -> Inferred { FieldEntryConfig::new("Query".to_owned(), field_name, false, false, "query-node-resolver".to_owned(), HashMap::new()) }
}
