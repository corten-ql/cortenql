// Draft only. Source core/service/runtime/src/main/kotlin/viaduct/service/runtime/StandardViaduct.kt
use std::collections::{HashMap, HashSet};
use vd_shared_apiannotations::internal_api::InternalApi;
use vd_shared_apiannotations::visible_for_test::VisibleForTest;
use vd_shared_bootstrap::execution_registry::InjectionStrategy;
use vd_engine_wiring::engine_configuration::EngineConfiguration;
use vd_engine_api::engine_execution_context::EngineExecutionContext;
use vd_engine_api::engine_schema::EngineSchema;
use vd_engine_api::graph_ql_build_error::GraphQLBuildError;
use vd_engine_api::module_config_source::ModuleConfigSource;
use vd_engine_api::viaduct_resolver_instrumentation::ViaductResolverInstrumentation;
use vd_engine_api::checker_executor_factory::CheckerExecutorFactory;
use vd_engine_api::coroutine_interop::CoroutineInterop;
use vd_engine_api::field_selectivity_provider::FieldSelectivityProvider;
use vd_engine_api::materialized_field_value_reader::MaterializedFieldValueReader;
use vd_engine_api::proxy_resolver_factory::ProxyResolverFactory;
use vd_engine_runtime::default_coroutine_interop::DefaultCoroutineInterop;
use vd_engine_runtime::tenant_name_resolver::TenantNameResolver;
use vd_engine_runtime::viaduct_data_fetcher_exception_handler::ViaductDataFetcherExceptionHandler;
use vd_engine_runtime::dispatcher_registry_factory::AbstractDispatcherRegistryFactory;
use vd_engine_runtime::execution_registry_config_source_collector::ExecutionRegistryConfigSourceCollector;
use vd_engine_runtime::missing_resolver_validator::MissingResolversException;
use vd_engine_runtime::required_selections_are_schematically_valid::RequiredSelectionsAreInvalid;
use vd_service_api::execution_input::ExecutionInput;
use vd_service_api::execution_result::ExecutionResult;
use vd_service_api::schema_id::SchemaId;
use vd_service_api::viaduct::Viaduct;
use vd_service_api::error_reporter::ErrorReporter;
use vd_service_api::global_id_codec::GlobalIDCodec;
use vd_service_api::resolver_error_builder::ResolverErrorBuilder;
use vd_service_api::tenant_module_injector_factory::TenantModuleInjectorFactory;
use vd_service_api::global_id_codec_default::GlobalIDCodecDefault;
use vd_shared_utils::logger_property::logger;

// Kotlin line 57
pub struct StandardViaduct {
    pub engine_registry: EngineRegistry,
    coroutine_interop: CoroutineInterop,
    standard_viaduct_factory: Factory,
// REVIEW excluded engine selector:     flag_manager: FlagManager,
    pub chooses_engine_per_request: bool,
}

impl StandardViaduct {
// REVIEW excluded engine selector:     pub fn new(engine_registry: EngineRegistry, coroutine_interop: CoroutineInterop, standard_viaduct_factory: Factory, flag_manager: FlagManager) -> Self {
// REVIEW excluded engine selector:         Self { engine_registry, coroutine_interop, standard_viaduct_factory, flag_manager, chooses_engine_per_request: todo!("derive property at Kotlin line 491") }
    }

// REVIEW excluded engine selector:     fn engine_kind_for_request(&self) -> EngineKind { todo!("translate WhenExpression at Kotlin line 497") }

    fn schema_not_found_result(&self, schema_id: SchemaId) -> Standard {
        let error: GJGraphQLError = GraphqlErrorBuilder::new_error()::message(format!("Schema not found for schemaId={}", schema_id))::build();
        return GJExecutionResultImpl::new_execution_result()::add_error(error)::build()::to_standard_execution_result();
    }

    async fn execute_on_engine(&self, execution_input: ExecutionInput, schema_id: SchemaId) -> Standard {
        let engine = todo!("translate TryExpression at Kotlin line 525");
        let execution_result = engine.execute(execution_input.to_engine_execution_input(), false);
        let result_with_data = if execution_result.is_data_present { execution_result } else { execution_result.todo!("translate CallExpression at Kotlin line 534") };
        return result_with_data.with_sorted_errors().to_standard_execution_result();
    }

    pub async fn execute(&self, execution_input: ExecutionInput, schema_id: SchemaId) -> Standard { self.coroutine_interop.todo!("translate CallExpression at Kotlin line 551").await_() }

    pub fn reactive_execute(&self, execution_input: ExecutionInput, schema_id: SchemaId) -> Flow<ExecutionResult> { todo!("translate CallExpression at Kotlin line 564") }

    pub fn execute_async(&self, execution_input: ExecutionInput, schema_id: SchemaId, executor: Executor) -> CompletableFuture<Standard> { self.coroutine_interop.todo!("translate CallExpression at Kotlin line 599") }

    pub fn get_applied_scopes(&self, schema_id: SchemaId) -> HashSet<String> {
        return get_schema(schema_id).scopes();
    }

    pub fn get_schema(&self, schema_id: SchemaId) -> EngineSchema { self.engine_registry.get_schema(schema_id) }

    pub fn create_with_reused_schemas(&self, schema_config: SchemaConfiguration) -> StandardViaduct {
        return self.standard_viaduct_factory.create_with_reused_schemas(schema_config, self.engine_registry);
    }

    pub fn get_engine(&self, schema_id: SchemaId) -> GraphQL { (todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 649").unwrap_or_else(|| todo!("map exception to Result at Kotlin line 650"))).get_graph_ql() }

    pub fn create_engine_execution_context(&self, schema_id: SchemaId, request_context: Option<KotlinAny>, incremental_execution: bool) -> EngineExecutionContext {
        let engine = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 666").unwrap_or_else(|| todo!("map exception to Result at Kotlin line 667"));
        return engine.create_engine_execution_context(request_context, incremental_execution);
    }

// REVIEW excluded engine selector:     pub fn get_engine(&self, schema_id: SchemaId, kind: EngineKind) -> GraphQL { graph_ql_java_compat(schema_id, kind).get_graph_ql() }

// REVIEW excluded engine selector:     pub fn create_engine_execution_context(&self, schema_id: SchemaId, kind: EngineKind, request_context: Option<KotlinAny>, incremental_execution: bool) -> EngineExecutionContext { graph_ql_java_compat(schema_id, kind).create_engine_execution_context(request_context, incremental_execution) }

// REVIEW excluded engine selector:     pub fn get_full_schema_engine(&self, kind: EngineKind) -> GraphQL { (todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 691").unwrap_or_else(|| todo!("map exception to Result at Kotlin line 692"))).get_graph_ql() }

// REVIEW excluded engine selector:     fn graph_ql_java_compat(&self, schema_id: SchemaId, kind: EngineKind) -> EngineGraphQLJavaCompat { todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 699").unwrap_or_else(|| todo!("map exception to Result at Kotlin line 700")) }
}

pub struct StandardViaduct_Factory {
    injector: Injector,
}

impl StandardViaduct_Factory {
    pub fn new(injector: Injector) -> Self {
        Self { injector }
    }

    pub fn create_for_schema(&self, schema_config: SchemaConfiguration) -> StandardViaduct {
        let schema_module = SchemaScopedModule::new(schema_config);
        let child_injector = self.injector.create_child_injector(schema_module);
        return child_injector.get_instance(todo!("translate ClassLiteralExpression at Kotlin line 93").java);
    }

    pub fn create_with_reused_schemas(&self, schema_config: SchemaConfiguration, existing_engine_registry: EngineRegistry) -> StandardViaduct {
        let schema_module = SchemaScopedModule::new(schema_config, existing_engine_registry);
        let child_injector = self.injector.create_child_injector(schema_module);
        return child_injector.get_instance(todo!("translate ClassLiteralExpression at Kotlin line 113").java);
    }
}

pub struct StandardViaduct_Builder {
    airbnb_mode_enabled: bool,
    instrumentation: Option<Instrumentation>,
// REVIEW excluded engine selector:     flag_manager: Option<FlagManager>,
    checker_executor_factory: Option<CheckerExecutorFactory>,
    checker_executor_factory_creator: Box<dyn Fn(Inferred) -> Option<Inferred>>,
    data_fetcher_exception_handler: Option<DataFetcherExceptionHandler>,
    resolver_error_reporter: Option<ErrorReporter>,
    resolver_error_builder: Option<ResolverErrorBuilder>,
    coroutine_interop: Option<CoroutineInterop>,
    schema_configuration: SchemaConfiguration,
    document_provider_factory: Option<DocumentProviderFactory>,
    tenant_name_resolver: TenantNameResolver,
    tenant_module_injector_factory: Option<TenantModuleInjectorFactory>,
    executor_registry_config_sources: Option<Vec<ModuleConfigSource>>,
    executor_registry_grt_package_prefix: Option<String>,
    chain_instrumentation_with_defaults: bool,
    default_query_node_resolvers_enabled: bool,
    meter_registry: Option<MeterRegistry>,
    resolver_instrumentation: Option<ViaductResolverInstrumentation>,
    field_selectivity_provider: Option<FieldSelectivityProvider>,
    engine2_resolver_registry_factory: Option<Engine2ResolverRegistryFactory>,
    materialized_field_value_reader: Option<MaterializedFieldValueReader>,
    allow_subscriptions: bool,
    global_id_codec: Option<GlobalIDCodec>,
    proxy_resolver_factory: Option<ProxyResolverFactory>,
    lenient_resolver_validation: bool,
}

impl StandardViaduct_Builder {
    pub fn new() -> Self {
// REVIEW excluded engine selector:         Self { airbnb_mode_enabled: false, instrumentation: None, flag_manager: None, checker_executor_factory: None, checker_executor_factory_creator: None, data_fetcher_exception_handler: None, resolver_error_reporter: None, resolver_error_builder: None, coroutine_interop: None, schema_configuration: SchemaConfiguration::default, document_provider_factory: None, tenant_name_resolver: TenantNameResolver::new(), tenant_module_injector_factory: None, executor_registry_config_sources: None, executor_registry_grt_package_prefix: None, chain_instrumentation_with_defaults: false, default_query_node_resolvers_enabled: true, meter_registry: None, resolver_instrumentation: None, field_selectivity_provider: None, engine2_resolver_registry_factory: None, materialized_field_value_reader: None, allow_subscriptions: false, global_id_codec: None, proxy_resolver_factory: None, lenient_resolver_validation: false }
    }

    pub fn enable_airbnb_bypass_do_not_use(&self, tenant_name_resolver: TenantNameResolver) -> Builder { todo!("translate CallExpression at Kotlin line 150") }

    pub fn with_tenant_module_injector_factory(&self, tenant_module_injector_factory: TenantModuleInjectorFactory) -> Builder { todo!("translate CallExpression at Kotlin line 161") }

    pub fn with_executor_registry_config_sources(&self, executor_registry_config_sources: Vec<ModuleConfigSource>, grt_package_prefix: Option<String>) -> Builder { todo!("translate CallExpression at Kotlin line 170") }

    pub fn without_default_query_node_resolvers(&self, enabled: bool) -> Builder { todo!("translate CallExpression at Kotlin line 182") }

    pub fn with_checker_executor_factory(&self, checker_executor_factory: CheckerExecutorFactory) -> Builder { todo!("translate CallExpression at Kotlin line 187") }

    pub fn with_checker_executor_factory_creator(&self, factory_creator: Box<dyn Fn(EngineSchema) -> CheckerExecutorFactory>) -> Builder { todo!("translate CallExpression at Kotlin line 192") }

    pub fn with_schema_configuration(&self, schema_configuration: SchemaConfiguration) -> Builder { todo!("translate CallExpression at Kotlin line 198") }

    pub fn with_document_provider_factory(&self, document_provider_factory: DocumentProviderFactory) -> Builder { todo!("translate CallExpression at Kotlin line 203") }

// REVIEW excluded engine selector:     pub fn with_flag_manager(&self, flag_manager: FlagManager) -> Builder { todo!("translate CallExpression at Kotlin line 208") }

    pub fn with_data_fetcher_exception_handler(&self, data_fetcher_exception_handler: DataFetcherExceptionHandler) -> Builder { todo!("translate CallExpression at Kotlin line 213") }

    pub fn with_resolver_error_reporter(&self, resolver_error_reporter: ErrorReporter) -> Builder { todo!("translate CallExpression at Kotlin line 218") }

    pub fn with_data_fetcher_error_builder(&self, resolver_error_builder: ResolverErrorBuilder) -> Builder { todo!("translate CallExpression at Kotlin line 223") }

    pub fn with_instrumentation(&self, instrumentation: Option<Instrumentation>, chain_instrumentation_with_defaults: bool) -> Builder { todo!("translate CallExpression at Kotlin line 232") }

    pub fn with_coroutine_interop(&self, coroutine_interop: CoroutineInterop) -> Inferred { todo!("translate CallExpression at Kotlin line 238") }

    pub fn get_schema_configuration(&self) -> SchemaConfiguration { self.schema_configuration }

    pub fn with_meter_registry(&self, meter_registry: MeterRegistry) -> Inferred { todo!("translate CallExpression at Kotlin line 246") }

    pub fn with_resolver_instrumentation(&self, resolver_instrumentation: ViaductResolverInstrumentation) -> Builder { todo!("translate CallExpression at Kotlin line 251") }

    pub fn with_field_selectivity_provider(&self, field_selectivity_provider: FieldSelectivityProvider) -> Builder { todo!("translate CallExpression at Kotlin line 259") }

    pub fn with_engine2_resolver_registry_factory(&self, factory: Engine2ResolverRegistryFactory) -> Builder { todo!("translate CallExpression at Kotlin line 269") }

    pub fn with_materialized_field_value_reader(&self, materialized_field_value_reader: MaterializedFieldValueReader) -> Builder { todo!("translate CallExpression at Kotlin line 273") }

    pub fn with_global_id_codec(&self, global_id_codec: GlobalIDCodec) -> Builder { todo!("translate CallExpression at Kotlin line 286") }

    pub fn allow_subscriptions(&self, allow: bool) -> Inferred { todo!("translate CallExpression at Kotlin line 292") }

    pub fn with_proxy_resolver_factory(&self, proxy_resolver_factory: ProxyResolverFactory) -> Builder { todo!("translate CallExpression at Kotlin line 304") }

    pub fn with_lenient_resolver_validation(&self, lenient: bool) -> Builder { todo!("translate CallExpression at Kotlin line 314") }

    pub fn build(&self) -> StandardViaduct { build_with_optional_reused_schemas(None) }

    pub fn build_with_reused_schemas(&self, existing_viaduct: StandardViaduct) -> StandardViaduct { build_with_optional_reused_schemas(existing_viaduct) }

    fn build_with_optional_reused_schemas(&self, existing_viaduct: Option<StandardViaduct>) -> StandardViaduct {
        let final_global_id_codec = self.global_id_codec.unwrap_or_else(|| GlobalIDCodecDefault);
        let engine_configuration = todo!("translate CallExpression at Kotlin line 336");
        let explicit_sources = self.executor_registry_config_sources;
        if self.tenant_module_injector_factory == None && explicit_sources != None {
            explicit_sources.todo!("translate CallExpression at Kotlin line 368");
        };
        let module_config_sources = explicit_sources.unwrap_or_else(|| if self.tenant_module_injector_factory != None {
            ExecutionRegistryConfigSourceCollector::from_resources();
        } else {
            todo!("translate DestructuringDeclaration at Kotlin line 377");
            if service_defined.is_not_empty() {
                log.warn("Skipping service-defined execution manifests because no TenantModuleInjectorFactory is configured: {}".to_owned(), service_defined.todo!("translate CallExpression at Kotlin line 382"));
            };
            default_injected;
        });
        let module_bootstrap_configuration = ModuleBootstrapConfiguration::new(module_config_sources, self.tenant_module_injector_factory, self.executor_registry_grt_package_prefix, self.default_query_node_resolvers_enabled);
        let parent_module = StandardViaductModule::new(module_bootstrap_configuration, engine_configuration, self.tenant_name_resolver, self.checker_executor_factory, self.checker_executor_factory_creator, self.document_provider_factory, self.proxy_resolver_factory, self.lenient_resolver_validation);
        todo!("translate TryExpression at Kotlin line 405");
    }

    fn has_subscriptions(&self, schema: EngineSchema) -> bool {
        return schema.schema.subscription_type != None;
    }

    fn throw_dispatcher_registry_error(&self, exception: ProvisionException) -> GraphQLBuildError {
        return todo!("translate WhenExpression at Kotlin line 463");
    }
}

pub struct StandardViaduct_Builder_Companion {
    pub log: Inferred,
}

impl StandardViaduct_Builder_Companion {
    pub fn new() -> Self {
        Self { log: todo!("derive property at Kotlin line 119") }
    }
}
