// Draft only. Source core/service/wiring/src/test/kotlin/viaduct/service/ViaductBuilderTest.kt
use std::collections::{HashMap, HashSet};
use vd_engine_wiring::engine_impl::EngineImpl;
use vd_engine_api::engine_schema::EngineSchema;
use vd_engine_api::graph_ql_build_error::GraphQLBuildError;
use vd_engine_api::tests::engine_test_module::EngineTestModule;
use vd_engine_api::tests::mock_executors::MockExecutorCodeInjector;
use vd_engine_api::checker_executor_factory::CheckerExecutorFactory;
use vd_engine_api::proxy_resolver_factory::ProxyResolverFactory;
use vd_service_api::execution_input::ExecutionInput;
use vd_service_api::schema_id::SchemaId;
use vd_service_api::code_injector::CodeInjector;
use vd_service_api::decoded_global_id::DecodedGlobalID;
use vd_service_api::error_reporter::ErrorReporter;
use vd_service_api::global_id_codec::GlobalIDCodec;
use vd_service_api::tenant_module_injector_factory::NaiveTenantModuleInjectorFactory;
use vd_service_api::resolver_error_builder::ResolverErrorBuilder;
use vd_service_api::tenant_module_injector_factory::TenantModuleInjectorFactory;
use vd_service_runtime::schema_configuration::SchemaConfiguration;
use vd_service_runtime::standard_viaduct::StandardViaduct;

// Kotlin line 34
pub struct ViaductBuilderTest {
    pub scoped_schemas: Inferred,
// REVIEW excluded engine selector:     pub flag_manager: Inferred,
}

impl ViaductBuilderTest {
    pub fn new() -> Self {
// REVIEW excluded engine selector:         Self { scoped_schemas: vec![SchemaScopeInfo::Scoped::new("public".to_owned(), set_of("publicScope".to_owned()))], flag_manager: MockFlagManager::runtime_flags_enabled }
    }

    pub fn test_builder_proxy(&self) {
// REVIEW excluded engine selector:         ViaductBuilder::new()::with_flag_manager(self.flag_manager)::with_lenient_resolver_validation()::with_scoped_schemas(self.scoped_schemas)::build()::todo!("translate CallExpression at Kotlin line 46");
    }

    pub fn base_schema_scope_info_executes_across_all_scopes_but_hides_tenant_local_fields(&self, engine2_enabled: bool) {
// REVIEW excluded engine selector:         let viaduct = ViaductBuilder::new()::with_flag_manager(MockFlagManager::for_engine(engine2_enabled, self.flag_manager))::with_tenant_module_injector_factory(NaiveTenantModuleInjectorFactory)::with_scoped_schemas(vec![SchemaScopeInfo::base])::build();
        let standard_viaduct = assert_instance_of(todo!("translate ClassLiteralExpression at Kotlin line 60").java, viaduct);
        assert_instance_of(if engine2_enabled { todo!("translate ClassLiteralExpression at Kotlin line 61").java } else { todo!("translate ClassLiteralExpression at Kotlin line 61").java }, standard_viaduct.engine_registry.get_engine(SchemaId::base));
        let visible_result = viaduct.execute_async(ExecutionInput::create("{ basePublicFieldA basePublicFieldB }".to_owned()), SchemaId::base).join();
        assert_eq!(map_of(todo!("translate BinaryExpression at Kotlin line 67"), todo!("translate BinaryExpression at Kotlin line 67")), visible_result.get_data());
        assert!(visible_result.errors.is_empty());
        let tenant_local_result = viaduct.execute_async(ExecutionInput::create("{ baseTenantLocalField }".to_owned()), SchemaId::base).join();
        assert_eq!(None, tenant_local_result.get_data());
        assert!(tenant_local_result.errors.single().message.contains("Field 'baseTenantLocalField' in type 'Query' is undefined".to_owned()));
    }

    pub fn base_schema_scope_info_executes_the_base_view_of_an_unscoped_schema(&self, engine2_enabled: bool) {
        let sdl = "extend type Query { unscopedVisibleField: String }".to_owned();
        let schema_configuration = SchemaConfiguration::from_sdl(sdl, set_of(SchemaConfiguration::scope_config::base));
        let module = todo!("translate CallExpression at Kotlin line 92");
// REVIEW excluded engine selector:         let viaduct = StandardViaduct::Builder::new()::with_tenant_module_injector_factory(MockExecutorCodeInjector::new(module.mock_executor_registry))::with_executor_registry_config_sources(vec![module.to_module_config_source()])::with_flag_manager(MockFlagManager::for_engine(engine2_enabled, self.flag_manager))::with_schema_configuration(schema_configuration)::build();
        let result = viaduct.execute_async(ExecutionInput::create("{ unscopedVisibleField }".to_owned()), SchemaId::base).join();
        assert_eq!(map_of(todo!("translate BinaryExpression at Kotlin line 107")), result.get_data());
        assert!(result.errors.is_empty());
    }

    pub fn test_with_meter_registry(&self) {
        let meter_registry = SimpleMeterRegistry::new();
// REVIEW excluded engine selector:         let viaduct = ViaductBuilder::new()::with_flag_manager(self.flag_manager)::with_lenient_resolver_validation()::with_scoped_schemas(self.scoped_schemas)::with_meter_registry(meter_registry)::build();
        assert_not_null(viaduct);
    }

    pub fn test_with_resolver_error_reporter(&self) {
        let error_reporter = todo!("translate CallExpression at Kotlin line 126");
// REVIEW excluded engine selector:         let viaduct = ViaductBuilder::new()::with_flag_manager(self.flag_manager)::with_lenient_resolver_validation()::with_scoped_schemas(self.scoped_schemas)::with_resolver_error_reporter(error_reporter)::build();
        assert_not_null(viaduct);
    }

    pub fn test_with_data_fetcher_error_builder(&self) {
        let error_builder = ResolverErrorBuilder::noop;
// REVIEW excluded engine selector:         let viaduct = ViaductBuilder::new()::with_flag_manager(self.flag_manager)::with_lenient_resolver_validation()::with_scoped_schemas(self.scoped_schemas)::with_data_fetcher_error_builder(error_builder)::build();
        assert_not_null(viaduct);
    }

    pub fn test_method_chaining(&self) {
        let meter_registry = SimpleMeterRegistry::new();
        let error_reporter = ErrorReporter::noop;
        let error_builder = ResolverErrorBuilder::noop;
        let builder = ViaductBuilder::new();
// REVIEW excluded engine selector:         let result = builder.with_flag_manager(self.flag_manager).with_lenient_resolver_validation().with_scoped_schemas(self.scoped_schemas).with_meter_registry(meter_registry).with_resolver_error_reporter(error_reporter).with_data_fetcher_error_builder(error_builder).with_proxy_resolver_factory(ProxyResolverFactory::no_op);
        assert_same(builder, result);
        let viaduct = result.build();
        assert_not_null(viaduct);
    }

    pub fn test_all_observability_methods_together(&self) {
        let meter_registry = SimpleMeterRegistry::new();
        let error_reporter = ErrorReporter::noop;
        let error_builder = ResolverErrorBuilder::noop;
// REVIEW excluded engine selector:         let viaduct = ViaductBuilder::new()::with_flag_manager(self.flag_manager)::with_lenient_resolver_validation()::with_scoped_schemas(self.scoped_schemas)::with_meter_registry(meter_registry)::with_resolver_error_reporter(error_reporter)::with_data_fetcher_error_builder(error_builder)::build();
        assert_not_null(viaduct);
    }

    pub fn test_observability_with_other_builder_methods(&self) {
        let meter_registry = SimpleMeterRegistry::new();
        let error_reporter = ErrorReporter::noop;
// REVIEW excluded engine selector:         let viaduct = ViaductBuilder::new()::with_flag_manager(self.flag_manager)::with_meter_registry(meter_registry)::with_lenient_resolver_validation()::with_resolver_error_reporter(error_reporter)::with_scoped_schemas(self.scoped_schemas)::build();
        assert_not_null(viaduct);
    }

    pub fn test_builder_returns_correct_instance(&self) {
        let meter_registry = SimpleMeterRegistry::new();
        let builder = ViaductBuilder::new();
        let returned = builder.with_meter_registry(meter_registry);
        assert_same(builder, returned);
        assert_eq!(builder, returned);
    }

    pub fn registering_no_views_at_all_is_rejected(&self) {
        let message = todo!("translate PostfixExpression at Kotlin line 225");
        assert!(message.contains("SchemaScopeInfo.Base".to_owned()), message);
    }

    pub fn strict_mode_rejects_missing_resolver_at_build_time(&self) {
        let exception = todo!("translate CallExpression at Kotlin line 234");
        assert!(todo!("translate PostfixExpression at Kotlin line 240").contains("helloWorld".to_owned()));
    }

    pub fn test_with_tenant_module_injector_factory(&self) {
        let injector_factory = todo!("translate ObjectLiteralExpression at Kotlin line 245");
// REVIEW excluded engine selector:         let viaduct = ViaductBuilder::new()::with_flag_manager(self.flag_manager)::with_tenant_module_injector_factory(injector_factory)::with_lenient_resolver_validation()::with_scoped_schemas(self.scoped_schemas)::build();
        assert_not_null(viaduct);
    }

    pub fn test_with_global_id_codec(&self) {
        let codec = todo!("translate ObjectLiteralExpression at Kotlin line 263");
// REVIEW excluded engine selector:         let viaduct = ViaductBuilder::new()::with_flag_manager(self.flag_manager)::with_lenient_resolver_validation()::with_scoped_schemas(self.scoped_schemas)::with_global_id_codec(codec)::build();
        assert_not_null(viaduct);
    }

    pub fn test_with_checker_executor_factory_creator(&self) {
        let factory = todo!("translate ObjectLiteralExpression at Kotlin line 287");
// REVIEW excluded engine selector:         let viaduct = ViaductBuilder::new()::with_flag_manager(self.flag_manager)::with_lenient_resolver_validation()::with_scoped_schemas(self.scoped_schemas)::todo!("translate CallExpression at Kotlin line 303")::build();
        assert_not_null(viaduct);
    }

    pub fn builds_with_an_injector_factory_and_a_classpath_module_index(&self) {
// REVIEW excluded engine selector:         let viaduct = ViaductBuilder::new()::with_flag_manager(self.flag_manager)::with_tenant_module_injector_factory(NaiveTenantModuleInjectorFactory)::with_lenient_resolver_validation()::with_scoped_schemas(self.scoped_schemas)::build();
        assert_not_null(viaduct);
    }
}
