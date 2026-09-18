// Draft only. Source core/service/runtime/src/test/kotlin/viaduct/service/runtime/EngineRegistryTest.kt
use std::collections::{HashMap, HashSet};
use vd_engine_wiring::engine_factory::EngineFactory;
use vd_engine_wiring::schema_factory::SchemaFactory;
use vd_engine_api::engine_graph_ql_java_compat::EngineGraphQLJavaCompat;
use vd_engine_api::engine::Engine;
use vd_engine_api::engine_schema::EngineSchema;
use vd_engine_api::engine_schema::FullSchema;
use vd_engine_api::tests::engine_test_module::EngineTestModule;
use vd_engine_api::tests::mock_executors::MockExecutorCodeInjector;
use vd_engine_runtime::composite_local_context::CompositeLocalContext;
use vd_engine_runtime::scoped_future::with_thread_local_coroutine_context;
use vd_shared_graphql::scoped_schema_builder::SchemaScopingMode;
use vd_service_api::schema_id::SchemaId;

// Kotlin line 39
pub struct EngineRegistryTest {

}

impl EngineRegistryTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn factory_create_successful_creation_with_base_schema_only(&self) {
        let schema_factory = create_schema_factory();
        let document_provider_factory = create_document_provider_factory();
        let factory = EngineRegistry::Factory::new(schema_factory, document_provider_factory);
        let config = SchemaConfiguration::from_sdl(SIMPLE_SDL);
        let registry = factory.create(config);
        let base_schema = registry.get_schema(SchemaId::base);
        assert_valid_schema(base_schema);
    }

    pub fn factory_create_base_schema_filters_tenant_local_fields_but_full_schema_keeps_them(&self) {
        let schema_factory = create_schema_factory();
        let document_provider_factory = create_document_provider_factory();
        let factory = EngineRegistry::Factory::new(schema_factory, document_provider_factory);
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 128").trim_indent();
        let registry = factory.create(SchemaConfiguration::from_sdl(sdl));
        let base_schema = registry.get_schema(SchemaId::base);
        let full_schema = registry.get_full_schema();
        assert_not_null(base_schema.schema.query_type.get_field_definition("publicField".to_owned()));
        assert_null(base_schema.schema.query_type.get_field_definition("internalOnly".to_owned()));
        assert_not_null(full_schema.schema.query_type.get_field_definition("internalOnly".to_owned()));
    }

    pub fn factory_create_scoped_schemas_filter_tenant_local_fields_from_full_schema(&self) {
        let schema_factory = create_schema_factory();
        let document_provider_factory = create_document_provider_factory();
        let factory = EngineRegistry::Factory::new(schema_factory, document_provider_factory);
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 151").trim_indent();
        let schema_id = SchemaId::Scoped::new("public".to_owned(), set_of("public".to_owned()));
        let registry = factory.create(SchemaConfiguration::from_sdl(sdl, set_of(SchemaConfiguration::scope_config::Scoped::new(schema_id.id, schema_id.scope_ids))));
        let scoped_schema = registry.get_schema(schema_id);
        assert_not_null(scoped_schema.schema.query_type.get_field_definition("publicField".to_owned()));
        assert_null(scoped_schema.schema.query_type.get_field_definition("internalOnly".to_owned()));
        assert_not_null(registry.get_full_schema().schema.query_type.get_field_definition("internalOnly".to_owned()));
    }

    pub fn factory_create_explicit_base_schema_config_uses_the_base_view(&self) {
        let schema_factory = create_schema_factory();
        let document_provider_factory = create_document_provider_factory();
        let factory = EngineRegistry::Factory::new(schema_factory, document_provider_factory);
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 180").trim_indent();
        let registry = factory.create(SchemaConfiguration::from_sdl(sdl, set_of(SchemaConfiguration::scope_config::base)));
        let base_schema = registry.get_schema(SchemaId::base);
        assert_not_null(base_schema.schema.query_type.get_field_definition("publicField".to_owned()));
        assert_null(base_schema.schema.query_type.get_field_definition("internalOnly".to_owned()));
        assert_not_null(registry.get_full_schema().schema.query_type.get_field_definition("internalOnly".to_owned()));
    }

    pub fn with_nothing_declared_the_universe_is_inferred_from_the_schema(&self) {
        let mode = scoping_mode(create_schema_from_sdl(SCOPED_SDL), HashSet::new());
        assert_eq!(set_of("admin".to_owned(), "public".to_owned(), "internal".to_owned(), "lazy".to_owned(), "resource".to_owned(), "test".to_owned(), "sdl".to_owned()), (todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 208")).valid_scopes);
    }

    pub fn a_declared_universe_replaces_what_the_schema_mentions(&self) {
        let mode = scoping_mode(create_schema_from_sdl(SCOPED_SDL), set_of("public".to_owned(), "unused".to_owned()));
        assert_eq!(set_of("public".to_owned(), "unused".to_owned()), (todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 216")).valid_scopes);
    }

    pub fn a_wildcard_only_schema_is_unscoped_by_inference_and_scope_aware_once_declared(&self) {
        let wildcard_only = create_schema_from_sdl(WILDCARD_ONLY_SDL);
        assert_eq!(SchemaScopingMode::unscoped, scoping_mode(wildcard_only, HashSet::new()));
        assert_eq!(set_of("public".to_owned()), (todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 226")).valid_scopes);
    }

    pub fn factory_create_successful_creation_with_base_and_scoped_schemas(&self) {
        let schema_factory = create_schema_factory();
        let document_provider_factory = create_document_provider_factory();
        let factory = EngineRegistry::Factory::new(schema_factory, document_provider_factory);
        let scope_configs = set_of(SchemaConfiguration::scope_config::base, SchemaConfiguration::scope_config::Scoped::new("admin".to_owned(), set_of("admin".to_owned())), SchemaConfiguration::scope_config::Scoped::new("public".to_owned(), set_of("public".to_owned())));
        let config = SchemaConfiguration::from_sdl(SCOPED_SDL, scope_configs);
        let registry = factory.create(config);
        let base_schema = registry.get_schema(SchemaId::base);
        assert_valid_schema(base_schema);
        let admin_schema = registry.get_schema(SchemaId::Scoped::new("admin".to_owned(), set_of("admin".to_owned())));
        assert_valid_schema(admin_schema);
        let public_schema = registry.get_schema(SchemaId::Scoped::new("public".to_owned(), set_of("public".to_owned())));
        assert_valid_schema(public_schema);
    }

    pub fn factory_create_registers_only_explicitly_configured_schema_views(&self) {
        let factory = EngineRegistry::Factory::new(create_schema_factory(), create_document_provider_factory());
        let scoped_schema_id = SchemaId::Scoped::new("public".to_owned(), set_of("public".to_owned()));
        let config = SchemaConfiguration::from_sdl(SCOPED_SDL, set_of(SchemaConfiguration::scope_config::Scoped::new("public".to_owned(), set_of("public".to_owned()))));
        let registry = factory.create(config);
        assert_eq!(set_of(scoped_schema_id), registry.get_registered_schema_ids());
        todo!("translate CallExpression at Kotlin line 266");
    }

    pub fn factory_create_scoped_views_require_a_scope_aware_schema(&self) {
        let schema_factory = create_schema_factory();
        let document_provider_factory = create_document_provider_factory();
        let factory = EngineRegistry::Factory::new(schema_factory, document_provider_factory);
        let config = SchemaConfiguration::from_sdl(SIMPLE_SDL, set_of(SchemaConfiguration::scope_config::Scoped::new("admin".to_owned(), set_of("admin".to_owned()))));
        let exception = todo!("translate CallExpression at Kotlin line 282");
        assert!(todo!("translate PostfixExpression at Kotlin line 287").contains("Cannot build a scoped schema view from an unscoped schema.".to_owned()), exception.message);
    }

    pub fn factory_create_handles_lazy_schemas_correctly(&self) {
        let schema_factory = create_schema_factory();
        let document_provider_factory = create_document_provider_factory();
        let factory = EngineRegistry::Factory::new(schema_factory, document_provider_factory);
        let scope_configs = set_of(SchemaConfiguration::scope_config::Scoped::new("lazy-scope".to_owned(), set_of("lazy".to_owned())));
        let config = SchemaConfiguration::from_sdl(SCOPED_SDL, scope_configs, true);
        let registry = factory.create(config);
        let lazy_schema = registry.get_schema(SchemaId::Scoped::new("lazy-scope".to_owned(), set_of("lazy".to_owned())));
        assert_valid_schema(lazy_schema);
    }

    pub fn get_schema_throws_schema_not_found_exception_for_invalid_schema_id(&self) {
        let schema_factory = create_schema_factory();
        let document_provider_factory = create_document_provider_factory();
        let factory = EngineRegistry::Factory::new(schema_factory, document_provider_factory);
        let config = SchemaConfiguration::from_sdl(SIMPLE_SDL);
        let registry = factory.create(config);
        let invalid_id = SchemaId::Scoped::new("nonexistent".to_owned(), set_of("test".to_owned()));
        let exception = todo!("translate CallExpression at Kotlin line 325");
        assert_eq!("No schema registered for schema ID: Scoped(id=nonexistent, scopeIds=[test])".to_owned(), exception.message);
    }

    pub fn get_schema_multiple_accesses_return_same_schema_instance(&self) {
        let schema_factory = create_schema_factory();
        let document_provider_factory = create_document_provider_factory();
        let factory = EngineRegistry::Factory::new(schema_factory, document_provider_factory);
        let scope_configs = set_of(SchemaConfiguration::scope_config::Scoped::new("lazy-test".to_owned(), set_of("lazy".to_owned())));
        let config = SchemaConfiguration::from_sdl(SCOPED_SDL, scope_configs, true);
        let registry = factory.create(config);
        let lazy_schema_id = SchemaId::Scoped::new("lazy-test".to_owned(), set_of("lazy".to_owned()));
        let schema1 = registry.get_schema(lazy_schema_id);
        let schema2 = registry.get_schema(lazy_schema_id);
        let schema3 = registry.get_schema(lazy_schema_id);
        assert_same(schema1, schema2);
        assert_same(schema2, schema3);
    }

    pub fn get_engine_returns_engine_for_valid_schema_id(&self) {
        let schema_factory = create_schema_factory();
        let document_provider_factory = create_document_provider_factory();
        let engine_factory = create_engine_factory();
        let factory = EngineRegistry::Factory::new(schema_factory, document_provider_factory);
        let config = SchemaConfiguration::from_sdl(SIMPLE_SDL);
        let registry = factory.create(config);
        registry.set_engine_factory(engine_factory);
        let engine = registry.get_engine(SchemaId::base);
        assert_not_null(engine);
    }

    pub fn get_engine_passes_the_base_schema_view_to_the_engine_factory(&self) {
        let schema_factory = create_schema_factory();
        let document_provider_factory = create_document_provider_factory();
        let factory = EngineRegistry::Factory::new(schema_factory, document_provider_factory);
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 382").trim_indent();
        let mut selected_schema: Option<EngineSchema> = None;
        let engine_factory = todo!("translate CallExpression at Kotlin line 391");
        let registry = factory.create(SchemaConfiguration::from_sdl(sdl));
        registry.set_engine_factory(engine_factory);
        registry.get_engine(SchemaId::base);
        assert_instance_of(todo!("translate ClassLiteralExpression at Kotlin line 403").java, selected_schema);
        assert!(todo!("translate IsExpression at Kotlin line 404"));
        assert_null(todo!("translate PostfixExpression at Kotlin line 405").schema.query_type.get_field_definition("internalOnly".to_owned()));
    }

    pub fn get_full_schema_graph_ql_engine_donotuse_validates_against_full_schema(&self, engine2_enabled: bool) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 411").trim_indent();
        let module = todo!("translate CallExpression at Kotlin line 417");
        let registry = StandardViaduct::Builder::new()::with_flag_manager(MockFlagManager::for_engine(engine2_enabled))::with_schema_configuration(SchemaConfiguration::from_sdl(sdl))::with_tenant_module_injector_factory(MockExecutorCodeInjector::new(module.mock_executor_registry))::with_executor_registry_config_sources(vec![module.to_module_config_source()])::build()::engine_registry;
        let base_engine = registry.get_engine(SchemaId::base);
        let full_schema_engine = registry.get_full_schema_engine();
        let base_result = execute_query(registry.get_graph_ql_engine_donotuse(SchemaId::base), execution_input_for("{ internalOnly }".to_owned(), base_engine));
        let full_result = execute_query(registry.get_full_schema_graph_ql_engine_donotuse(), execution_input_for("{ internalOnly }".to_owned(), full_schema_engine));
        assert!(base_result.errors.todo!("translate CallExpression at Kotlin line 442"), base_result.errors.to_string());
        assert!(full_result.errors.is_empty(), full_result.errors.to_string());
        assert_eq!(map_of(todo!("translate BinaryExpression at Kotlin line 446")), full_result.get_data());
    }

    pub fn get_full_schema_engine_uses_a_distinct_document_provider_schema_id(&self) {
        let providers_by_schema_id = HashMap::new();
        let document_provider_factory = todo!("translate CallExpression at Kotlin line 452");
        let registry = EngineRegistry::Factory::new(create_schema_factory(), document_provider_factory)::create(SchemaConfiguration::from_sdl(SIMPLE_SDL));
        registry.set_engine_factory(create_engine_factory());
        registry.get_engine(SchemaId::base);
        registry.get_full_schema_engine();
        assert_eq!(2, providers_by_schema_id.len());
        let base_provider = providers_by_schema_id.get_value(SchemaId::base);
        let full_schema_provider = providers_by_schema_id.entries.todo!("translate CallExpression at Kotlin line 466").value;
        assert_not_same(base_provider, full_schema_provider);
    }

    fn execution_input_for(&self, query: String, engine: Engine) -> ExecutionInput { ExecutionInput::new_execution_input()::query(query)::local_context(CompositeLocalContext::with_contexts((todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 476")).create_engine_execution_context(None)))::build() }

    fn execute_query(&self, engine: GraphQL, execution_input: ExecutionInput) -> Inferred { kotlinx.coroutines.todo!("translate CallExpression at Kotlin line 482") }

    pub fn get_engine_caches_engine_instances(&self) {
        let schema_factory = create_schema_factory();
        let document_provider_factory = create_document_provider_factory();
        let engine_factory = create_engine_factory();
        let factory = EngineRegistry::Factory::new(schema_factory, document_provider_factory);
        let config = SchemaConfiguration::from_sdl(SIMPLE_SDL);
        let registry = factory.create(config);
        registry.set_engine_factory(engine_factory);
        let engine1 = registry.get_engine(SchemaId::base);
// REVIEW excluded engine selector:         let engine2 = registry.get_engine(SchemaId::base);
        let engine3 = registry.get_engine(SchemaId::base);
// REVIEW excluded engine selector:         assert_same(engine1, engine2);
// REVIEW excluded engine selector:         assert_same(engine2, engine3);
    }

    pub fn get_engine_creates_separate_engine_for_each_schema_id(&self) {
        let schema_factory = create_schema_factory();
        let document_provider_factory = create_document_provider_factory();
        let engine_factory = create_engine_factory();
        let factory = EngineRegistry::Factory::new(schema_factory, document_provider_factory);
        let scope_configs = set_of(SchemaConfiguration::scope_config::base, SchemaConfiguration::scope_config::Scoped::new("admin".to_owned(), set_of("admin".to_owned())));
        let config = SchemaConfiguration::from_sdl(SCOPED_SDL, scope_configs);
        let registry = factory.create(config);
        registry.set_engine_factory(engine_factory);
        let base_engine = registry.get_engine(SchemaId::base);
        let admin_engine = registry.get_engine(SchemaId::Scoped::new("admin".to_owned(), set_of("admin".to_owned())));
        assert_not_null(base_engine);
        assert_not_null(admin_engine);
        assert_not_same(base_engine, admin_engine);
    }

    pub fn get_engine_throws_schema_not_found_exception_for_invalid_schema_id(&self) {
        let schema_factory = create_schema_factory();
        let document_provider_factory = create_document_provider_factory();
        let engine_factory = create_engine_factory();
        let factory = EngineRegistry::Factory::new(schema_factory, document_provider_factory);
        let config = SchemaConfiguration::from_sdl(SIMPLE_SDL);
        let registry = factory.create(config);
        registry.set_engine_factory(engine_factory);
        let invalid_id = SchemaId::Scoped::new("nonexistent".to_owned(), set_of("test".to_owned()));
        let exception = todo!("translate CallExpression at Kotlin line 543");
        assert_eq!("No schema registered for schema ID: Scoped(id=nonexistent, scopeIds=[test])".to_owned(), exception.message);
    }

    pub fn get_engine_works_with_lazy_schemas(&self) {
        let schema_factory = create_schema_factory();
        let document_provider_factory = create_document_provider_factory();
        let engine_factory = create_engine_factory();
        let factory = EngineRegistry::Factory::new(schema_factory, document_provider_factory);
        let scope_configs = set_of(SchemaConfiguration::scope_config::Scoped::new("lazy-engine".to_owned(), set_of("lazy".to_owned())));
        let config = SchemaConfiguration::from_sdl(SCOPED_SDL, scope_configs, true);
        let registry = factory.create(config);
        registry.set_engine_factory(engine_factory);
        let lazy_schema_id = SchemaId::Scoped::new("lazy-engine".to_owned(), set_of("lazy".to_owned()));
        let engine = registry.get_engine(lazy_schema_id);
        assert_not_null(engine);
    }

    pub fn factory_create_handles_from_resources_configuration(&self) {
        let schema_factory = create_schema_factory();
        let document_provider_factory = create_document_provider_factory();
        let factory = EngineRegistry::Factory::new(schema_factory, document_provider_factory);
        let scope_configs = set_of(SchemaConfiguration::scope_config::base, SchemaConfiguration::scope_config::Scoped::new("resources-scope".to_owned(), set_of("resource".to_owned())));
        let config = SchemaConfiguration::from_resources("com.test.schema".to_owned(), Regex::new(".*\\.graphqls".to_owned()), scope_configs);
        let registry = factory.create(config);
        let base_schema = registry.get_schema(SchemaId::base);
        assert_valid_schema(base_schema);
        let scoped_schema = registry.get_schema(SchemaId::Scoped::new("resources-scope".to_owned(), set_of("resource".to_owned())));
        assert_valid_schema(scoped_schema);
    }

    pub fn factory_create_handles_from_schema_configuration(&self) {
        let schema_factory = create_schema_factory();
        let document_provider_factory = create_document_provider_factory();
        let factory = EngineRegistry::Factory::new(schema_factory, document_provider_factory);
        let base_schema = create_schema_from_sdl(SCOPED_SDL);
        let scope_configs = set_of(SchemaConfiguration::scope_config::base, SchemaConfiguration::scope_config::Scoped::new("from-schema".to_owned(), set_of("test".to_owned())));
        let config = SchemaConfiguration::from_schema(base_schema, scope_configs);
        let registry = factory.create(config);
        let registered_base_schema = registry.get_schema(SchemaId::base);
        assert_valid_schema(registered_base_schema);
        assert_same(registry.get_full_schema(), registered_base_schema, "Base should reuse the full schema when no filtering is needed".to_owned());
        assert_same(base_schema.schema, registered_base_schema.schema, "fromSchema should use the exact provided schema".to_owned());
        let scoped_schema = registry.get_schema(SchemaId::Scoped::new("from-schema".to_owned(), set_of("test".to_owned())));
        assert_valid_schema(scoped_schema);
    }

    pub fn factory_create_builds_full_schema_exactly_once_for_multiple_scoped_schemas(&self) {
        let schema_factory = mockk();
        let mut build_count = 0;
        todo!("translate BinaryExpression at Kotlin line 632");
        let document_provider_factory = create_document_provider_factory();
        let factory = EngineRegistry::Factory::new(schema_factory, document_provider_factory);
        let scope_configs = set_of(SchemaConfiguration::scope_config::Scoped::new("admin".to_owned(), set_of("admin".to_owned())), SchemaConfiguration::scope_config::Scoped::new("public".to_owned(), set_of("public".to_owned())), SchemaConfiguration::scope_config::Scoped::new("internal".to_owned(), set_of("internal".to_owned())));
        let config = SchemaConfiguration::from_sdl(SCOPED_SDL, scope_configs);
        factory.create(config);
        assert_eq!(1, build_count, "SchemaFactory.fromSdl should be called exactly once, not once per scope".to_owned());
    }

    pub fn get_engine_caches_engine_instances_per_schema_id(&self) {
        let schema_factory = create_schema_factory();
        let document_provider_factory = create_document_provider_factory();
        let engine_factory = create_engine_factory();
        let factory = EngineRegistry::Factory::new(schema_factory, document_provider_factory);
        let scope_configs = set_of(SchemaConfiguration::scope_config::base, SchemaConfiguration::scope_config::Scoped::new("admin".to_owned(), set_of("admin".to_owned())));
        let config = SchemaConfiguration::from_sdl(SCOPED_SDL, scope_configs);
        let registry = factory.create(config);
        registry.set_engine_factory(engine_factory);
        let base_engine1 = registry.get_engine(SchemaId::base);
        let base_engine2 = registry.get_engine(SchemaId::base);
        let base_engine3 = registry.get_engine(SchemaId::base);
        let admin_engine1 = registry.get_engine(SchemaId::Scoped::new("admin".to_owned(), set_of("admin".to_owned())));
        let admin_engine2 = registry.get_engine(SchemaId::Scoped::new("admin".to_owned(), set_of("admin".to_owned())));
        assert_same(base_engine1, base_engine2, "Repeated calls for Base should return same engine".to_owned());
        assert_same(base_engine2, base_engine3, "Repeated calls for Base should return same engine".to_owned());
        assert_same(admin_engine1, admin_engine2, "Repeated calls for admin should return same engine".to_owned());
    }

    pub fn get_engine_creates_distinct_engines_for_different_schema_i_ds(&self) {
        let schema_factory = create_schema_factory();
        let document_provider_factory = create_document_provider_factory();
        let engine_factory = create_engine_factory();
        let factory = EngineRegistry::Factory::new(schema_factory, document_provider_factory);
        let scope_configs = set_of(SchemaConfiguration::scope_config::base, SchemaConfiguration::scope_config::Scoped::new("admin".to_owned(), set_of("admin".to_owned())), SchemaConfiguration::scope_config::Scoped::new("public".to_owned(), set_of("public".to_owned())), SchemaConfiguration::scope_config::Scoped::new("internal".to_owned(), set_of("internal".to_owned())));
        let config = SchemaConfiguration::from_sdl(SCOPED_SDL, scope_configs);
        let registry = factory.create(config);
        registry.set_engine_factory(engine_factory);
        let base_engine = registry.get_engine(SchemaId::base);
        let admin_engine = registry.get_engine(SchemaId::Scoped::new("admin".to_owned(), set_of("admin".to_owned())));
        let public_engine = registry.get_engine(SchemaId::Scoped::new("public".to_owned(), set_of("public".to_owned())));
        let internal_engine = registry.get_engine(SchemaId::Scoped::new("internal".to_owned(), set_of("internal".to_owned())));
        assert_not_same(base_engine, admin_engine, "Base and admin engines should be different".to_owned());
        assert_not_same(base_engine, public_engine, "Base and public engines should be different".to_owned());
        assert_not_same(admin_engine, public_engine, "Admin and public engines should be different".to_owned());
        assert_not_same(admin_engine, internal_engine, "Admin and internal engines should be different".to_owned());
        assert_not_same(public_engine, internal_engine, "Public and internal engines should be different".to_owned());
    }

    pub fn get_engine_builds_and_caches_one_engine_per_schema_id_and_kind(&self) {
        let created_kinds = vec![];
        let engine_factory = todo!("translate CallExpression at Kotlin line 711");
        let registry = EngineRegistry::Factory::new(create_schema_factory(), create_document_provider_factory())::create(SchemaConfiguration::from_sdl(SIMPLE_SDL));
        registry.set_engine_factory(engine_factory);
// REVIEW excluded engine selector:         let current = registry.get_engine(SchemaId::base, EngineKind::current);
// REVIEW excluded engine selector:         let engine2 = registry.get_engine(SchemaId::base, EngineKind::engine2);
// REVIEW excluded engine selector:         assert_not_same(current, engine2);
// REVIEW excluded engine selector:         assert_same(current, registry.get_engine(SchemaId::base, EngineKind::current));
// REVIEW excluded engine selector:         assert_same(engine2, registry.get_engine(SchemaId::base, EngineKind::engine2));
// REVIEW excluded engine selector:         assert_eq!(vec![EngineKind::current, EngineKind::engine2], created_kinds);
    }

    pub fn get_engine_without_a_kind_returns_the_cached_engine_of_the_default_kind(&self) {
        let registry = EngineRegistry::Factory::new(create_schema_factory(), create_document_provider_factory())::create(SchemaConfiguration::from_sdl(SIMPLE_SDL));
        registry.set_engine_factory(create_engine_factory());
// REVIEW excluded engine selector:         assert_same(registry.get_engine(SchemaId::base, EngineKind::current), registry.get_engine(SchemaId::base));
// REVIEW excluded engine selector:         assert_not_same(registry.get_engine(SchemaId::base, EngineKind::engine2), registry.get_engine(SchemaId::base));
    }

    pub fn get_full_schema_engine_each_kind_gets_its_own_cached_full_schema_engine(&self) {
        let created_kinds = vec![];
        let engine_factory = todo!("translate CallExpression at Kotlin line 743");
        let registry = EngineRegistry::Factory::new(create_schema_factory(), create_document_provider_factory())::create(SchemaConfiguration::from_sdl(SIMPLE_SDL));
        registry.set_engine_factory(engine_factory);
// REVIEW excluded engine selector:         let current = registry.get_full_schema_engine(EngineKind::current);
// REVIEW excluded engine selector:         let engine2 = registry.get_full_schema_engine(EngineKind::engine2);
// REVIEW excluded engine selector:         assert_not_same(current, engine2);
        assert_same(current, registry.get_full_schema_engine());
// REVIEW excluded engine selector:         assert_same(engine2, registry.get_full_schema_engine(EngineKind::engine2));
// REVIEW excluded engine selector:         assert_eq!(vec![EngineKind::current, EngineKind::engine2], created_kinds);
    }

    pub fn get_engine_each_kind_of_a_schema_gets_its_own_document_provider(&self) {
        let providers_by_kind = HashMap::new();
        let engine_factory = todo!("translate CallExpression at Kotlin line 767");
        let registry = EngineRegistry::Factory::new(create_schema_factory(), todo!("translate CallExpression at Kotlin line 773"))::create(SchemaConfiguration::from_sdl(SIMPLE_SDL));
        registry.set_engine_factory(engine_factory);
// REVIEW excluded engine selector:         registry.get_engine(SchemaId::base, EngineKind::current);
// REVIEW excluded engine selector:         registry.get_engine(SchemaId::base, EngineKind::engine2);
// REVIEW excluded engine selector:         assert_not_same(providers_by_kind.get_value(EngineKind::current), providers_by_kind.get_value(EngineKind::engine2));
    }

    pub fn register_schema_registers_the_base_view_explicitly(&self) {
        let factory = EngineRegistry::Factory::new(create_schema_factory(), create_document_provider_factory());
        let config = SchemaConfiguration::from_sdl(SIMPLE_SDL, HashSet::new());
        config.register_schema(SchemaId::base, todo!("translate LambdaExpression at Kotlin line 791"));
        let registry = factory.create(config);
        assert_eq!(set_of(SchemaId::base), registry.get_registered_schema_ids());
        assert_valid_schema(registry.get_schema(SchemaId::base));
    }

    pub fn register_schema_can_register_schema_dynamically_with_compute_block(&self) {
        let schema_factory = create_schema_factory();
        let document_provider_factory = create_document_provider_factory();
        let factory = EngineRegistry::Factory::new(schema_factory, document_provider_factory);
        let config = SchemaConfiguration::from_sdl(SIMPLE_SDL);
        let custom_schema_id = SchemaId::Scoped::new("custom".to_owned(), set_of("custom".to_owned()));
        config.register_schema(custom_schema_id, todo!("translate LambdaExpression at Kotlin line 808"));
        let registry = factory.create(config);
        let custom_schema = registry.get_schema(custom_schema_id);
        assert_valid_schema(custom_schema);
    }

    pub fn register_schema_lazy_schema_is_initialized_on_first_access(&self) {
        let schema_factory = create_schema_factory();
        let document_provider_factory = create_document_provider_factory();
        let factory = EngineRegistry::Factory::new(schema_factory, document_provider_factory);
        let config = SchemaConfiguration::from_sdl(SIMPLE_SDL);
        let lazy_schema_id = SchemaId::Scoped::new("lazy-registered".to_owned(), set_of("lazy".to_owned()));
        let mut compute_block_called = false;
        config.register_schema(lazy_schema_id, todo!("translate LambdaExpression at Kotlin line 828"), true);
        let registry = factory.create(config);
        assert_eq!(false, compute_block_called);
        registry.get_schema(lazy_schema_id);
        assert_eq!(true, compute_block_called);
    }

    pub fn register_schema_non_lazy_schema_is_initialized_immediately_during_create(&self) {
        let schema_factory = create_schema_factory();
        let document_provider_factory = create_document_provider_factory();
        let factory = EngineRegistry::Factory::new(schema_factory, document_provider_factory);
        let config = SchemaConfiguration::from_sdl(SIMPLE_SDL);
        let eager_schema_id = SchemaId::Scoped::new("eager-registered".to_owned(), set_of("eager".to_owned()));
        let mut compute_block_called = false;
        config.register_schema(eager_schema_id, todo!("translate LambdaExpression at Kotlin line 856"));
        assert_eq!(false, compute_block_called);
        factory.create(config);
        assert_eq!(true, compute_block_called);
    }

    pub fn register_schema_does_not_replace_existing_registration_with_same_id(&self) {
        let schema_factory = create_schema_factory();
        let document_provider_factory = create_document_provider_factory();
        let factory = EngineRegistry::Factory::new(schema_factory, document_provider_factory);
        let config = SchemaConfiguration::from_sdl(SIMPLE_SDL);
        let schema_id = SchemaId::Scoped::new("duplicate-test".to_owned(), set_of("test".to_owned()));
        let first_schema = create_schema_from_sdl("type Query { first: String }".to_owned());
        let second_schema = create_schema_from_sdl("type Query { second: String }".to_owned());
        config.register_schema(schema_id, todo!("translate LambdaExpression at Kotlin line 881"));
        config.register_schema(schema_id, todo!("translate LambdaExpression at Kotlin line 882"));
        let registry = factory.create(config);
        let retrieved_schema = registry.get_schema(schema_id);
        assert_same(first_schema.schema, retrieved_schema.schema);
        assert_not_same(second_schema.schema, retrieved_schema.schema);
    }

    pub fn register_schema_can_work_alongside_from_sdl_schemas(&self) {
        let schema_factory = create_schema_factory();
        let document_provider_factory = create_document_provider_factory();
        let factory = EngineRegistry::Factory::new(schema_factory, document_provider_factory);
        let scope_config = SchemaConfiguration::scope_config::Scoped::new("fromSdl".to_owned(), set_of("sdl".to_owned()));
        let config = SchemaConfiguration::from_sdl(SCOPED_SDL, set_of(SchemaConfiguration::scope_config::base, scope_config));
        let registered_schema_id = SchemaId::Scoped::new("registered".to_owned(), set_of("registered".to_owned()));
        config.register_schema(registered_schema_id, todo!("translate LambdaExpression at Kotlin line 904"));
        let registry = factory.create(config);
        let base_schema = registry.get_schema(SchemaId::base);
        assert_valid_schema(base_schema);
        let from_sdl_schema = registry.get_schema(SchemaId::Scoped::new("fromSdl".to_owned(), set_of("sdl".to_owned())));
        assert_valid_schema(from_sdl_schema);
        let registered_schema = registry.get_schema(registered_schema_id);
        assert_valid_schema(registered_schema);
    }

    pub fn register_schema_registered_schemas_work_with_get_engine(&self) {
        let schema_factory = create_schema_factory();
        let document_provider_factory = create_document_provider_factory();
        let engine_factory = create_engine_factory();
        let factory = EngineRegistry::Factory::new(schema_factory, document_provider_factory);
        let config = SchemaConfiguration::from_sdl(SIMPLE_SDL);
        let registered_schema_id = SchemaId::Scoped::new("engine-test".to_owned(), set_of("engine".to_owned()));
        config.register_schema(registered_schema_id, todo!("translate LambdaExpression at Kotlin line 928"));
        let registry = factory.create(config);
        registry.set_engine_factory(engine_factory);
        let engine = registry.get_engine(registered_schema_id);
        assert_not_null(engine);
// REVIEW excluded engine selector:         let engine2 = registry.get_engine(registered_schema_id);
// REVIEW excluded engine selector:         assert_same(engine, engine2);
    }
}

pub struct EngineRegistryTest_Companion {
    simple_sdl: String,
    scoped_sdl: String,
    wildcard_only_sdl: String,
}

impl EngineRegistryTest_Companion {
    pub fn new() -> Self {
        Self { simple_sdl: todo!("translate StringTemplateExpression at Kotlin line 41"), scoped_sdl: todo!("translate StringTemplateExpression at Kotlin line 47"), wildcard_only_sdl: todo!("translate StringTemplateExpression at Kotlin line 55") }
    }

    pub fn create_schema_from_sdl(&self, sdl: String) -> EngineSchema {
        let graph_ql_schema = UnExecutableSchemaGenerator::make_un_executable_schema(SchemaParser::new()::parse(sdl));
        return EngineSchema::new(graph_ql_schema);
    }

    pub fn create_schema_factory(&self) -> SchemaFactory {
        let schema_factory = mockk();
        todo!("translate BinaryExpression at Kotlin line 72");
        todo!("translate BinaryExpression at Kotlin line 77");
        return schema_factory;
    }

    pub fn create_document_provider_factory(&self) -> Inferred { mockk(true) }

    pub fn assert_valid_schema(&self, schema: EngineSchema) {
        assert_not_null(schema.schema, "GraphQL schema should not be null".to_owned());
        assert_not_null(schema.schema.query_type, "Query type should exist in schema".to_owned());
        assert_eq!("Query".to_owned(), schema.schema.query_type.name, "Query type should be named 'Query'".to_owned());
        assert_not_null(schema.schema.get_type("Query".to_owned()), "Query type should be retrievable".to_owned());
    }

    pub fn create_engine_factory(&self) -> EngineFactory {
        return todo!("translate CallExpression at Kotlin line 95");
    }

    fn create_engine(&self, schema: EngineSchema) -> Engine {
        return todo!("translate CallExpression at Kotlin line 104");
    }
}
