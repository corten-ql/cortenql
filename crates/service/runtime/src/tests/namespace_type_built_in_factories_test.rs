// Draft only. Source core/service/runtime/src/test/kotlin/viaduct/service/runtime/builtinresolvers/NamespaceTypeBuiltInFactoriesTest.kt
use std::collections::{HashMap, HashSet};
use vd_shared_bootstrap::execution_registry::ExecutionRegistryConfigFile;
use vd_shared_bootstrap::execution_registry::FieldEntryConfig;
use vd_engine_api::coordinate::Coordinate;
use vd_engine_api::engine_schema::EngineSchema;
use vd_service_api::code_injector::CodeInjector;

// Kotlin line 18
pub struct NamespaceTypeBuiltInFactoriesTest {
    object_mapper: Inferred,
}

impl NamespaceTypeBuiltInFactoriesTest {
    pub fn new() -> Self {
        Self { object_mapper: jackson_object_mapper() }
    }

    fn mk_schema(&self, sdl: String) -> EngineSchema {
        let full_sdl = format!("directive @namespaceType on OBJECT\n{}", sdl);
        return EngineSchema::new(UnExecutableSchemaGenerator::make_un_executable_schema(SchemaParser::new()::parse(full_sdl)));
    }

    fn test_registry(&self) -> Inferred { ExecutionRegistryConfigFile::new("1".to_owned(), todo!("translate ClassLiteralExpression at Kotlin line 29").java.name) }

    fn executor_factory(&self) -> Inferred { NamespaceTypeExecutorFactory::new(CodeInjector::naive, test_registry()) }

    pub fn config_factory_returns_null_when_schema_has_no_namespace_fields(&self) {
        assert_null(NamespaceTypeModuleConfigFactory::new(mk_schema("type Query { name: String }".to_owned()))::module_config_source());
    }

    pub fn config_factory_emits_entries_with_stable_tenant_name_and_executor_factory(&self) {
        let source = NamespaceTypeModuleConfigFactory::new(mk_schema(todo!("translate StringTemplateExpression at Kotlin line 43").trim_indent()))::module_config_source();
        assert_not_null(source);
        assert_eq!("viaduct.builtin.namespace_type".to_owned(), todo!("translate PostfixExpression at Kotlin line 51").tenant_name);
        let config = source.source.open_stream().todo!("translate CallExpression at Kotlin line 52");
        assert_eq!(todo!("translate ClassLiteralExpression at Kotlin line 53").java.name, config.executor_factory);
        assert_eq!(vec![todo!("translate BinaryExpression at Kotlin line 54")], config.fields.todo!("translate CallExpression at Kotlin line 54"));
    }

    pub fn config_factory_discovers_nested_namespace_fields(&self) {
        let schema = mk_schema(todo!("translate StringTemplateExpression at Kotlin line 60").trim_indent());
        let config = todo!("translate PostfixExpression at Kotlin line 66").source.open_stream().todo!("translate CallExpression at Kotlin line 67");
        assert_eq!(set_of(todo!("translate BinaryExpression at Kotlin line 69"), todo!("translate BinaryExpression at Kotlin line 69")), config.fields.todo!("translate CallExpression at Kotlin line 70").to_set());
    }

    pub fn config_factory_selects_only_namespace_typed_fields(&self) {
        let schema = mk_schema(todo!("translate StringTemplateExpression at Kotlin line 77").trim_indent());
        let config = todo!("translate PostfixExpression at Kotlin line 84").source.open_stream().todo!("translate CallExpression at Kotlin line 85");
        let file_based_coords = config.fields.todo!("translate CallExpression at Kotlin line 86").to_set();
        assert_eq!(set_of(Coordinate::new("Query".to_owned(), "outer".to_owned()), Coordinate::new("Outer".to_owned(), "inner".to_owned())), file_based_coords);
    }

    pub fn config_factory_throws_on_a_wrapped_namespace_type_field(&self) {
        let schema = mk_schema(todo!("translate StringTemplateExpression at Kotlin line 98").trim_indent());
        todo!("translate CallExpression at Kotlin line 104");
    }

    pub fn config_factory_discovers_namespace_fields_under_the_mutation_root(&self) {
        let schema = mk_schema(todo!("translate StringTemplateExpression at Kotlin line 112").trim_indent());
        let config = todo!("translate PostfixExpression at Kotlin line 120").source.open_stream().todo!("translate CallExpression at Kotlin line 121");
        let coords = config.fields.todo!("translate CallExpression at Kotlin line 122").to_set();
        assert_eq!(set_of(Coordinate::new("Mutation".to_owned(), "listings".to_owned()), Coordinate::new("Listings".to_owned(), "pricing".to_owned())), coords);
    }

    pub fn config_factory_discovers_namespace_fields_under_both_query_and_mutation_roots(&self) {
        let schema = mk_schema(todo!("translate StringTemplateExpression at Kotlin line 130").trim_indent());
        let config = todo!("translate PostfixExpression at Kotlin line 138").source.open_stream().todo!("translate CallExpression at Kotlin line 139");
        let coords = config.fields.todo!("translate CallExpression at Kotlin line 140").to_set();
        assert_eq!(set_of(Coordinate::new("Query".to_owned(), "queryListings".to_owned()), Coordinate::new("Mutation".to_owned(), "mutationListings".to_owned())), coords);
    }

    pub fn config_factory_handles_a_schema_with_no_mutation_type(&self) {
        let schema = mk_schema(todo!("translate StringTemplateExpression at Kotlin line 151").trim_indent());
        let config = todo!("translate PostfixExpression at Kotlin line 157").source.open_stream().todo!("translate CallExpression at Kotlin line 158");
        assert_eq!(vec![Coordinate::new("Query".to_owned(), "listings".to_owned())], config.fields.todo!("translate CallExpression at Kotlin line 159"));
    }

    pub fn executor_factory_reconstructs_a_resolver_for_a_namespace_field(&self) {
        let schema = mk_schema(todo!("translate StringTemplateExpression at Kotlin line 165").trim_indent());
        let executor = executor_factory().create_field_resolver_executor(FieldEntryConfig::new("Query".to_owned(), "listings".to_owned(), false, false, "namespace-type-resolver".to_owned(), HashMap::new()), schema);
        assert_eq!("Query.listings".to_owned(), executor.resolver_id);
    }

    pub fn executor_factory_rejects_a_missing_field(&self) {
        todo!("translate CallExpression at Kotlin line 179");
    }

    pub fn executor_factory_exposes_the_grt_prefix_constructor_used_by_the_bootstrap_path(&self) {
        let ctor = todo!("translate ClassLiteralExpression at Kotlin line 191").java.get_declared_constructor(todo!("translate ClassLiteralExpression at Kotlin line 192").java, todo!("translate ClassLiteralExpression at Kotlin line 193").java, todo!("translate ClassLiteralExpression at Kotlin line 194").java);
        let factory = ctor.new_instance(CodeInjector::naive, "com.example.grt".to_owned(), test_registry());
        let schema = mk_schema(todo!("translate StringTemplateExpression at Kotlin line 198").trim_indent());
        let executor = factory.create_field_resolver_executor(FieldEntryConfig::new("Query".to_owned(), "listings".to_owned(), false, false, "namespace-type-resolver".to_owned(), HashMap::new()), schema);
        assert_eq!("Query.listings".to_owned(), executor.resolver_id);
    }
}
