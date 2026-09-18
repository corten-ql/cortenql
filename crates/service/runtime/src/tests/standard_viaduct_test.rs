// Draft only. Source core/service/runtime/src/test/kotlin/viaduct/service/runtime/StandardViaductTest.kt
use std::collections::{HashMap, HashSet};
use vd_shared_apiannotations::internal_api::InternalApi;
use vd_shared_bootstrap::execution_registry::ExecutionRegistryConfigFile;
use vd_shared_bootstrap::execution_registry::FieldEntryConfig;
use vd_shared_bootstrap::execution_registry::InjectionStrategy;
use vd_shared_bootstrap::execution_registry::NodeEntryConfig;
use vd_shared_bootstrap::viaduct_resource_indexes::ViaductResourceIndexes;
use vd_engine_wiring::engine_impl::EngineImpl;
use vd_engine_api::incremental_execution_result::CompletedEntry;
use vd_engine_api::engine::Engine;
use vd_engine_api::engine_schema::EngineSchema;
use vd_engine_api::execution_input::ExecutionInput;
use vd_engine_api::graph_ql_build_error::GraphQLBuildError;
use vd_engine_api::incremental_execution_result::IncrementalEntry;
use vd_engine_api::incremental_execution_result::PendingEntry;
use vd_engine_api::module_config_source::ModuleConfigSource;
use vd_engine_api::tests::engine_test_module::EngineTestModule;
use vd_engine_api::tests::mock_executors::MockExecutorCodeInjector;
use vd_engine_api::tests::mocks::MockFieldUnbatchedResolverExecutor;
use vd_engine_api::tests::mocks::create_engine_object_data;
use vd_engine_api::coroutine_interop::CoroutineInterop;
use vd_engine_api::executor_factory::ExecutorFactory;
use vd_engine_api::field_resolver_executor::FieldResolverExecutor;
use vd_engine_api::materialized_field_value_reader::MaterializedFieldValueReader;
use vd_engine_api::node_resolver_executor::NodeResolverExecutor;
use vd_engine_runtime::default_coroutine_interop::DefaultCoroutineInterop;
use vd_engine_runtime::incremental_execution_result_impl::IncrementalExecutionResultImpl;
use vd_engine_runtime::tenant_name_resolver::TenantNameResolver;
use vd_engine_runtime::incremental_execution_result_impl::UpdateExecutionResultImpl;
use vd_shared_graphql::default_schema_factory::DefaultSchemaFactory;
use vd_service_api::execution_input::ExecutionInput;
use vd_service_api::execution_result::ExecutionResult;
use vd_service_api::execution_result::IncrementalEntry;
use vd_service_api::schema_id::SchemaId;
use vd_service_api::code_injector::CodeInjector;
use vd_service_api::input_stream_source::InputStreamSource;
use vd_service_api::tenant_module_injector_factory::SharedTenantModuleInjectorFactory;
use vd_service_api::tenant_module_injector_factory::TenantModuleInjectorFactory;

// Kotlin line 100
pub struct StandardViaductTest {
    subject: StandardViaduct,
    data_fetcher_exception_handler: DataFetcherExceptionHandler,
// REVIEW excluded engine selector:     flag_manager: FlagManager,
    schema_id: String,
}

impl StandardViaductTest {
    pub fn new() -> Self {
// REVIEW excluded engine selector:         Self { subject: todo!("derive property at Kotlin line 101"), data_fetcher_exception_handler: todo!("derive property at Kotlin line 102"), flag_manager: todo!("derive property at Kotlin line 103"), schema_id: "".to_owned() }
    }

    pub fn set_up(&self) {
// REVIEW excluded engine selector:         self.flag_manager = mockk();
        todo!("translate BinaryExpression at Kotlin line 109");
        self.data_fetcher_exception_handler = mockk();
    }

    fn create_simple_standard_viaduct(&self) {
        create_standard_viaduct();
    }

    fn create_standard_viaduct(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 121");
        let schema_configuration = SchemaConfiguration::from_sdl(sdl);
// REVIEW excluded engine selector:         self.subject = StandardViaduct::Builder::new()::with_flag_manager(self.flag_manager)::with_data_fetcher_exception_handler(self.data_fetcher_exception_handler)::with_schema_configuration(schema_configuration)::build();
    }

    pub fn tear_down(&self) {
        clear_all_mocks();
    }

    pub fn engine_selection_uses_construction_time_flags_when_engines_are_created_lazily(&self) {
        let sdl = "extend type Query { value: String @resolver }".to_owned();
        let supplied_module = todo!("translate CallExpression at Kotlin line 156");
        todo!("translate NamedFunction at Kotlin line 158");
        todo!("translate DestructuringDeclaration at Kotlin line 171");
        engine2_flags.engine2_enabled = false;
        assert!(todo!("translate IsExpression at Kotlin line 173"));
        todo!("translate DestructuringDeclaration at Kotlin line 175");
        legacy_flags.engine2_enabled = true;
        assert!(todo!("translate IsExpression at Kotlin line 177"));
    }

    pub fn per_request_mode_runs_each_request_on_the_engine_chosen_by_use_engine2(&self) {
        let flags = EngineFlags::new(true);
        let viaduct = context_package_viaduct_builder().with_flag_manager(flags).build();
        flags.use_engine2 = true;
        let engine2_package = viaduct.execute_context_package_query("OnEngine2".to_owned());
        flags.use_engine2 = false;
        let current_package = viaduct.execute_context_package_query("OnCurrent".to_owned());
        assert!(engine2_package.starts_with(RUNTIME2_PACKAGE), engine2_package);
        assert_false(current_package.starts_with(RUNTIME2_PACKAGE), current_package);
    }

    pub fn per_request_mode_runs_each_reactive_request_on_the_engine_chosen_by_use_engine2(&self) {
        let flags = EngineFlags::new(true);
        let viaduct = context_package_viaduct_builder().with_flag_manager(flags).build();
        flags.use_engine2 = true;
        let engine2_package = viaduct.reactive_execute_context_package_query("OnEngine2".to_owned());
        flags.use_engine2 = false;
        let current_package = viaduct.reactive_execute_context_package_query("OnCurrent".to_owned());
        assert!(engine2_package.starts_with(RUNTIME2_PACKAGE), engine2_package);
        assert_false(current_package.starts_with(RUNTIME2_PACKAGE), current_package);
    }

    pub fn engine2_enabled_runs_every_request_on_engine2_even_in_per_request_mode(&self) {
        let viaduct = context_package_viaduct_builder().with_flag_manager(EngineFlags::new(true, true, false)).build();
        let context_package = viaduct.execute_context_package_query("Query".to_owned());
        assert!(context_package.starts_with(RUNTIME2_PACKAGE), context_package);
    }

    pub fn use_engine2_is_ignored_outside_per_request_mode(&self) {
        let viaduct = context_package_viaduct_builder().with_flag_manager(EngineFlags::new(true)).build();
        let context_package = viaduct.execute_context_package_query("Query".to_owned());
        assert_false(context_package.starts_with(RUNTIME2_PACKAGE), context_package);
    }

    pub fn graphql_java_entry_points_use_the_current_engine_in_per_request_mode(&self) {
        let viaduct = context_package_viaduct_builder().with_flag_manager(EngineFlags::new(true, true)).build();
        todo!("translate CallExpression at Kotlin line 236");
        todo!("translate CallExpression at Kotlin line 237");
        todo!("translate CallExpression at Kotlin line 238");
        assert_instance_of(todo!("translate ClassLiteralExpression at Kotlin line 239").java, viaduct.engine_registry.get_engine(SchemaId::base));
    }

    pub fn requests_choose_their_own_engine_only_in_per_request_mode(&self) {
        todo!("translate NamedFunction at Kotlin line 245");
        assert!(chooses_engine_per_request(EngineFlags::new(true)));
        assert_false(chooses_engine_per_request(EngineFlags::new()));
        assert_false(chooses_engine_per_request(EngineFlags::new(true, true)));
    }

    pub fn graphql_java_entry_points_serve_the_engine_of_the_given_kind(&self) {
        let viaduct = context_package_viaduct_builder().with_flag_manager(EngineFlags::new(true)).build();
// REVIEW excluded engine selector:         assert_same(viaduct.engine_registry.get_engine(SchemaId::base, EngineKind::engine2).graph_ql(), viaduct.get_engine(SchemaId::base, EngineKind::engine2));
// REVIEW excluded engine selector:         assert_same(viaduct.engine_registry.get_engine(SchemaId::base, EngineKind::current).graph_ql(), viaduct.get_engine(SchemaId::base, EngineKind::current));
// REVIEW excluded engine selector:         assert_same(viaduct.engine_registry.get_full_schema_engine(EngineKind::engine2).graph_ql(), viaduct.get_full_schema_engine(EngineKind::engine2));
        assert!(todo!("translate IsExpression at Kotlin line 260"));
// REVIEW excluded engine selector:         assert_same(viaduct.engine_registry.get_full_schema_engine(EngineKind::current).graph_ql(), viaduct.get_full_schema_engine(EngineKind::current));
// REVIEW excluded engine selector:         let engine2_context_package = viaduct.create_engine_execution_context(SchemaId::base, EngineKind::engine2).java_class.package_name;
// REVIEW excluded engine selector:         let current_context_package = viaduct.create_engine_execution_context(SchemaId::base, EngineKind::current, None).java_class.package_name;
        assert!(engine2_context_package.starts_with(RUNTIME2_PACKAGE), engine2_context_package);
        assert_false(current_context_package.starts_with(RUNTIME2_PACKAGE), current_context_package);
    }

    pub fn per_request_mode_is_fixed_when_the_viaduct_is_built(&self) {
        let flags = EngineFlags::new();
        let viaduct = context_package_viaduct_builder().with_flag_manager(flags).build();
        flags.per_request = true;
        flags.use_engine2 = true;
        let context_package = viaduct.execute_context_package_query("Query".to_owned());
        assert_false(context_package.starts_with(RUNTIME2_PACKAGE), context_package);
        assert_false(viaduct.chooses_engine_per_request);
        let per_request_flags = EngineFlags::new(true);
        let per_request_viaduct = context_package_viaduct_builder().with_flag_manager(per_request_flags).build();
        per_request_flags.engine2_enabled = true;
        assert!(per_request_viaduct.chooses_engine_per_request);
    }

    fn context_package_viaduct_builder(&self) -> Builder {
        let sdl = "extend type Query { contextPackage: String @resolver }".to_owned();
        let module = todo!("translate CallExpression at Kotlin line 291");
        return StandardViaduct::Builder::new()::with_tenant_module_injector_factory(MockExecutorCodeInjector::new(module.mock_executor_registry))::with_executor_registry_config_sources(vec![module.to_module_config_source()])::with_schema_configuration(SchemaConfiguration::from_sdl(sdl));
    }

    fn execute_context_package_query(&self, operation_name: String) -> String {
        let result = todo!("translate CallExpression at Kotlin line 307");
        assert_eq!(vec![], result.errors);
        return todo!("translate PostfixExpression at Kotlin line 314").get_value("contextPackage".to_owned()).to_string();
    }

    fn reactive_execute_context_package_query(&self, operation_name: String) -> String {
        let result = todo!("translate CallExpression at Kotlin line 318");
        let data = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 324");
        return data["contextPackage".to_owned()].to_string();
    }

    pub fn complete_results_sort_errors_by_path_then_message(&self, entry_point: String) { todo!("translate CallExpression at Kotlin line 331") }

    pub fn reactive_execute_sorts_errors_in_the_initial_result_and_each_update_entry(&self) { todo!("translate CallExpression at Kotlin line 364") }

    pub fn execute_and_execute_async_wait_for_deferred_fields_and_return_complete_responses(&self, asynchronous: bool, engine2_enabled: bool) { todo!("translate CallExpression at Kotlin line 415") }

    pub fn execute_and_execute_async_forward_inputs_and_request_complete_execution(&self, asynchronous: bool) { todo!("translate CallExpression at Kotlin line 446") }

    pub fn reactive_execute_forwards_inputs_and_permits_incremental_execution_regardless_of_capability(&self, supports_incremental_execution: bool) { todo!("translate CallExpression at Kotlin line 487") }

    pub fn reactive_execute_delivers_results_across_the_coroutine_interop_boundary(&self, use_configured_executor: bool, engine2_enabled: bool) {
        Executors::todo!("translate CallExpression at Kotlin line 533")::as_coroutine_dispatcher()::todo!("translate CallExpression at Kotlin line 533");
    }

    pub fn reactive_execute_propagates_upstream_failure_while_updates_are_buffered(&self) { todo!("translate CallExpression at Kotlin line 626") }

    pub fn reactive_execute_reports_missing_schemas_without_resolving_fields(&self) { todo!("translate CallExpression at Kotlin line 680") }

    pub fn reactive_execute_is_cold_and_each_collection_forwards_initial_and_update_payloads(&self) { todo!("translate CallExpression at Kotlin line 700") }

    fn streaming_viaduct(&self, engine2_enabled: bool, resolve: Box<dyn Fn() -> String>) -> StandardViaduct {
        let sdl = "extend type Query { test: String @resolver }".to_owned();
        let module = todo!("translate CallExpression at Kotlin line 754");
// REVIEW excluded engine selector:         return StandardViaduct::Builder::new()::with_flag_manager(MockFlagManager::new(set_of_not_null(FlagManager::flags::engine2_enabled::todo!("translate CallExpression at Kotlin line 765"))))::with_tenant_module_injector_factory(MockExecutorCodeInjector::new(module.mock_executor_registry))::with_executor_registry_config_sources(vec![module.to_module_config_source()])::with_schema_configuration(SchemaConfiguration::from_sdl(sdl))::build()::todo!("translate CallExpression at Kotlin line 772");
    }

    pub fn test_register_scoped_schema_from_schema_registry_builder_builder(&self) {
        let full_schema = make_schema(todo!("translate StringTemplateExpression at Kotlin line 781").trim_indent());
        let schema_id = SchemaId::Scoped::new(self.schema_id, set_of("scope1".to_owned()));
        let config = SchemaConfiguration::from_schema(full_schema, set_of(schema_id.to_scope_config()));
        let viaduct_builder = StandardViaduct::Builder::new()::with_schema_configuration(config);
        let std_viaduct = viaduct_builder.build();
        let query_type = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 804");
        let query_fields = todo!("translate SafeQualifiedExpression at Kotlin line 805");
        assert_eq!(vec!["field1".to_owned(), "node".to_owned(), "nodes".to_owned()], query_fields);
    }

    pub fn execute_async_returns_error_for_missing_schema(&self) {
        let query = "{ test }".to_owned();
        let context = map_of(todo!("translate BinaryExpression at Kotlin line 813"));
        let execution_input = ExecutionInput::create(query, context);
        create_simple_standard_viaduct();
        todo!("translate CallExpression at Kotlin line 818");
    }

    pub fn build_should_throw_graph_ql_build_error_when_schema_contains_subscription_extension_in_oss_mode(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 829").trim_indent();
        let schema_configuration = SchemaConfiguration::from_sdl(sdl, HashSet::new());
        let exception = todo!("translate CallExpression at Kotlin line 840");
        assert_eq!("Viaduct does not currently support subscriptions.".to_owned(), exception.message);
    }

    pub fn subscription_validation_uses_the_base_view_when_base_is_not_registered(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 851").trim_indent();
        let schema_configuration = SchemaConfiguration::from_sdl(sdl, HashSet::new());
        let viaduct = todo!("translate CallExpression at Kotlin line 862");
        assert_eq!(HashSet::new(), viaduct.engine_registry.get_registered_schema_ids());
    }

    pub fn an_instance_registering_no_views_starts_and_then_serves_nothing(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 873").trim_indent();
        let viaduct = StandardViaduct::Builder::new()::with_schema_configuration(SchemaConfiguration::from_sdl(sdl, HashSet::new()))::build();
        vec![SchemaId::base, SchemaId::Scoped::new("publicSchema".to_owned(), set_of("default".to_owned()))].todo!("translate CallExpression at Kotlin line 882");
    }

    pub fn build_should_allow_subscription_when_airbnb_mode_enabled_is_true(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 893").trim_indent();
        let schema_configuration = SchemaConfiguration::from_sdl(sdl);
        todo!("translate CallExpression at Kotlin line 904");
    }

    pub fn build_should_succeed_when_schema_has_no_subscriptions_in_oss_mode(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 914").trim_indent();
        let schema_configuration = SchemaConfiguration::from_sdl(sdl);
        todo!("translate CallExpression at Kotlin line 925");
    }

    pub fn build_should_throw_graph_ql_build_error_when_resolver_field_has_no_registered_executor(&self, engine2_enabled: bool) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 935").trim_indent();
        let schema_configuration = SchemaConfiguration::from_sdl(sdl);
        let exception = todo!("translate CallExpression at Kotlin line 942");
        assert_eq!(true, todo!("translate SafeQualifiedExpression at Kotlin line 949"));
        assert_eq!("MissingResolversException".to_owned(), todo!("translate SafeQualifiedExpression at Kotlin line 950"));
    }

    pub fn build_should_throw_graph_ql_build_error_when_a_namespace_type_field_is_wrapped(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 958").trim_indent();
        let schema_configuration = SchemaConfiguration::from_sdl(sdl);
        todo!("translate CallExpression at Kotlin line 968");
    }

    pub fn build_rejects_tenant_replacements_for_built_in_field_resolvers(&self, engine2_enabled: bool, field_name: String) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 981").trim_indent();
        let module = todo!("translate CallExpression at Kotlin line 986");
        let exception = todo!("translate CallExpression at Kotlin line 990");
        assert!(todo!("translate PostfixExpression at Kotlin line 999").contains(format!("Cannot replace built-in field resolver for Query.{}", field_name)));
        assert!(todo!("translate PostfixExpression at Kotlin line 1000").contains("test/builtin-conflict".to_owned()));
        let builtin_api = if field_name == "listings".to_owned() { "builtin_namespace_type".to_owned() } else { "builtin_query_node".to_owned() };
        assert!(todo!("translate PostfixExpression at Kotlin line 1002").contains(builtin_api));
        assert_instance_of(todo!("translate ClassLiteralExpression at Kotlin line 1003").java, exception.cause);
    }

    pub fn build_allows_tenant_query_node_resolvers_when_built_ins_are_disabled(&self, engine2_enabled: bool) {
        let sdl = "type User implements Node { id: ID! }".to_owned();
        let module = todo!("translate CallExpression at Kotlin line 1010");
        todo!("translate CallExpression at Kotlin line 1015");
    }

    pub fn build_should_validate_tenant_local_resolver_fields_against_full_schema(&self, engine2_enabled: bool) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 1029").trim_indent();
        let schema_configuration = SchemaConfiguration::from_sdl(sdl);
        let exception = todo!("translate CallExpression at Kotlin line 1037");
        assert_eq!(true, todo!("translate SafeQualifiedExpression at Kotlin line 1044"));
        assert_eq!("MissingResolversException".to_owned(), todo!("translate SafeQualifiedExpression at Kotlin line 1045"));
    }

    pub fn build_should_succeed_with_lenient_resolver_validation_when_resolver_field_has_no_executor(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 1050").trim_indent();
        let schema_configuration = SchemaConfiguration::from_sdl(sdl);
        todo!("translate CallExpression at Kotlin line 1057");
    }

    pub fn with_tenant_module_injector_factory_routes_through_file_based_path_and_calls_finalize(&self) {
        let recording = RecordingFinalizingTenantModuleInjectorFactory::new();
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 1070").trim_indent();
        StandardViaduct::Builder::new()::with_tenant_module_injector_factory(recording)::with_executor_registry_config_sources(vec![])::with_schema_configuration(SchemaConfiguration::from_sdl(sdl))::build();
        assert_eq!(true, recording.finalized, "finalize() must be called via the file-based bootstrap path".to_owned());
    }

    pub fn builder_executes_a_default_injected_manifest_without_a_service_factory(&self, explicit_source: bool, resources: File) {
        let default_manifest = default_injected_registry_source();
        let builder = StandardViaduct::Builder::new()::with_schema_configuration(SchemaConfiguration::from_sdl("extend type Query { generatedRegistryTestField: String @resolver }".to_owned()));
        if explicit_source {
            builder.with_executor_registry_config_sources(vec![default_manifest]);
        } else {
            resources.write_indexed_manifests(todo!("translate BinaryExpression at Kotlin line 1099"), todo!("translate BinaryExpression at Kotlin line 1100"));
        };
        let viaduct = with_registry_class_loader(resources, todo!("translate CallableReferenceExpression at Kotlin line 1103"));
        let result = todo!("translate CallExpression at Kotlin line 1105");
        assert_eq!(vec![], result.errors);
        assert_eq!(map_of(todo!("translate BinaryExpression at Kotlin line 1113")), result.get_data());
    }

    pub fn builder_rejects_an_explicit_service_defined_manifest_without_a_service_factory(&self) {
        let error = todo!("translate CallExpression at Kotlin line 1118");
        assert!(error.message.or_empty().contains("<generatedregistrytest, kotlin>".to_owned()), error.message);
        assert!(error.message.or_empty().contains("generated-registry-explicit-service".to_owned()), error.message);
        assert!(error.message.or_empty().contains("TenantModuleInjectorFactory".to_owned()), error.message);
    }

    pub fn builder_can_start_without_an_index_or_a_service_factory(&self, resources: File) {
        todo!("translate CallExpression at Kotlin line 1138");
    }

    pub fn builder_without_a_service_factory_names_invalid_indexed_manifests(&self, manifest: String, resources: File) {
        resources.write_indexed_manifests(todo!("translate BinaryExpression at Kotlin line 1151"));
        let error = todo!("translate CallExpression at Kotlin line 1153");
        assert!(error.message.or_empty().contains(SERVICE_REGISTRY_PATH), error.message);
    }

    pub fn builder_without_a_service_factory_rejects_duplicate_indexed_service_manifest_keys(&self, resources: File) {
        let copy_path = SERVICE_REGISTRY_PATH::replace("/generatedregistrytest.json".to_owned(), "/copy.json".to_owned());
        let manifest = ExecutionRegistryConfigFile::to_json(generated_registry_config_source("service-only".to_owned()).config);
        resources.write_indexed_manifests(todo!("translate BinaryExpression at Kotlin line 1170"), todo!("translate BinaryExpression at Kotlin line 1170"));
        let error = todo!("translate CallExpression at Kotlin line 1172");
        assert!(error.message.or_empty().contains("<generatedregistrytest, kotlin>".to_owned()), error.message);
        assert!(error.message.or_empty().contains(SERVICE_REGISTRY_PATH), error.message);
        assert!(error.message.or_empty().contains(copy_path), error.message);
    }

    pub fn caller_supplied_module_config_sources_contribute_resolvers(&self, engine2_enabled: bool) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 1188").trim_indent();
        let supplied_module = todo!("translate CallExpression at Kotlin line 1193");
        let viaduct = StandardViaduct::Builder::new()::with_tenant_module_injector_factory(MockExecutorCodeInjector::new(supplied_module.mock_executor_registry))::with_executor_registry_config_sources(vec![supplied_module.to_module_config_source()])::with_schema_configuration(SchemaConfiguration::from_sdl(sdl))::with_flag_manager(MockFlagManager::for_engine(engine2_enabled))::build();
        let result = todo!("translate CallExpression at Kotlin line 1204");
        assert_eq!(vec![], result.errors);
        assert_eq!(map_of(todo!("translate BinaryExpression at Kotlin line 1215")), result.get_data());
    }

    pub fn configured_materialized_reader_reaches_nested_field_execution(&self, engine2_enabled: bool, custom_reader: bool) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 1225").trim_indent();
        let resolver_calls = AtomicInteger::new();
        let supplied_module = todo!("translate CallExpression at Kotlin line 1231");
// REVIEW excluded engine selector:         let builder = StandardViaduct::Builder::new()::with_tenant_module_injector_factory(MockExecutorCodeInjector::new(supplied_module.mock_executor_registry))::with_executor_registry_config_sources(vec![supplied_module.to_module_config_source()])::with_schema_configuration(SchemaConfiguration::from_sdl(sdl))::with_flag_manager(MockFlagManager::for_engine(engine2_enabled, MockFlagManager::new(set_of(FlagManager::flags::enable_mat_resolution))));
        if custom_reader {
            builder.with_materialized_field_value_reader(todo!("translate CallExpression at Kotlin line 1252"));
        };
        let viaduct = builder.build();
        let result = todo!("translate CallExpression at Kotlin line 1264");
        assert_eq!(vec![], result.errors);
        assert_eq!(map_of(todo!("translate BinaryExpression at Kotlin line 1277")), result.get_data());
        assert_eq!(1, resolver_calls.get());
    }

    pub fn build_with_reused_schemas_refreshes_generated_registry_sources_without_rebuilding_schemas(&self, engine2_enabled: bool) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 1290").trim_indent();
        let schema_configuration = SchemaConfiguration::from_sdl(sdl);
        let old_viaduct = StandardViaduct::Builder::new()::with_flag_manager(MockFlagManager::for_engine(engine2_enabled))::with_tenant_module_injector_factory(SharedTenantModuleInjectorFactory::new(CodeInjector::naive))::with_executor_registry_config_sources(vec![generated_registry_config_source("old-registry".to_owned())])::with_schema_configuration(schema_configuration)::build();
        let new_viaduct = StandardViaduct::Builder::new()::with_flag_manager(MockFlagManager::for_engine(engine2_enabled))::with_tenant_module_injector_factory(SharedTenantModuleInjectorFactory::new(CodeInjector::naive))::with_executor_registry_config_sources(vec![generated_registry_config_source("new-registry".to_owned())])::with_schema_configuration(schema_configuration)::build_with_reused_schemas(old_viaduct);
        let result = todo!("translate CallExpression at Kotlin line 1313");
        assert_same(old_viaduct.get_schema(SchemaId::base), new_viaduct.get_schema(SchemaId::base));
        assert_eq!(vec![], result.errors);
        assert_eq!(map_of(todo!("translate BinaryExpression at Kotlin line 1325")), result.get_data());
    }
}

pub struct StandardViaductTest_SuccessfulExecutionResult {

}

impl StandardViaductTest_SuccessfulExecutionResult {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn get_errors(&self) -> Vec<GraphQLError> { vec![] }

    pub fn get_data<T>(&self) -> Option<T> { None }

    pub fn is_data_present(&self) -> bool { true }

    pub fn get_extensions(&self) -> HashMap<KotlinAny, KotlinAny> { HashMap::new() }

    pub fn to_specification(&self) -> HashMap<String, KotlinAny> { HashMap::new() }
}

// Kotlin line 1329
pub const RUNTIME2_PACKAGE: &'static str = "viaduct.engine.runtime2";

// Kotlin line 1331
fn graph_ql(receiver: Engine) -> GraphQL { (todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 1331")).get_graph_ql() }

// Kotlin line 1333
pub struct EngineFlags {
    pub engine2_enabled: bool,
    pub per_request: bool,
    pub use_engine2: bool,
}

impl EngineFlags {
    pub fn new(engine2_enabled: bool, per_request: bool, use_engine2: bool) -> Self {
        Self { engine2_enabled, per_request, use_engine2 }
    }

    pub fn is_enabled(&self, flag: Flag) -> bool { todo!("translate WhenExpression at Kotlin line 1339") }
}

// Kotlin line 1347
pub struct MutableEngine2FlagManager {
    pub engine2_enabled: bool,
}

impl MutableEngine2FlagManager {
    pub fn new(engine2_enabled: bool) -> Self {
        Self { engine2_enabled }
    }

// REVIEW excluded engine selector:     pub fn is_enabled(&self, flag: Flag) -> bool { flag == FlagManager::flags::engine2_enabled && self.engine2_enabled }
}

// Kotlin line 1353
fn make_schema(schema: String) -> EngineSchema {
    return EngineSchema::new(UnExecutableSchemaGenerator::make_un_executable_schema(SchemaParser::new()::parse(schema)::todo!("translate CallExpression at Kotlin line 1356")));
}

// Kotlin line 1363
pub struct RecordingFinalizingTenantModuleInjectorFactory {
    pub finalized: bool,
}

impl RecordingFinalizingTenantModuleInjectorFactory {
    pub fn new() -> Self {
        Self { finalized: false }
    }

    pub async fn bootstrap(&self, tenant_name: String, tenant_bootstrap_class: Option<Class<KotlinAny>>) -> CodeInjector { CodeInjector::naive }

    pub async fn on_bootstrap_complete(&self) {
        self.finalized = true;
    }
}

// Kotlin line 1377
pub const DEFAULT_REGISTRY_PATH: &'static str = "META-INF/viaduct/execution-manifest/module/generatedregistrytest/generated/dev.test/generatedregistrytest.json";

// Kotlin line 1378
pub const SERVICE_REGISTRY_PATH: &'static str = "META-INF/viaduct/execution-manifest/module/generatedregistrytest/generated/com.airbnb.viaduct.module-gradle-plugin/generatedregistrytest.json";

// Kotlin line 1380
fn default_injected_registry_source() -> ModuleConfigSource {
    let config = generated_registry_config_source("default-injected".to_owned()).config.copy(ExecutionRegistryConfigFile::current_version, "dev.test:dev.test.gradle.plugin".to_owned(), InjectionStrategy::none);
    return ModuleConfigSource::from(InputStreamSource::from_string(ExecutionRegistryConfigFile::to_json(config), "default-injected".to_owned()));
}

// Kotlin line 1389
fn write_indexed_manifests(receiver: File, manifests: (String, String)) {
    manifests.todo!("translate CallExpression at Kotlin line 1390");
    resolve(ViaductResourceIndexes::execution_registry).todo!("translate CallExpression at Kotlin line 1396");
}

// Kotlin line 1402
fn with_registry_class_loader<T>(resources: File, block: Box<dyn Fn() -> T>) -> T { URLClassLoader::new(vec![resources.to_uri().to_url()], None)::todo!("translate CallExpression at Kotlin line 1406") }

// Kotlin line 1417
fn generated_registry_config_source(value: String) -> ModuleConfigSource { ModuleConfigSource::from(InputStreamSource::from_string(todo!("translate StringTemplateExpression at Kotlin line 1420").trim_indent(), format!("generated-registry-{}", value))) }

// Kotlin line 1445
pub struct GeneratedRegistryTestExecutorFactory {
    pub injector: CodeInjector,
    pub registry: ExecutionRegistryConfigFile,
}

impl GeneratedRegistryTestExecutorFactory {
    pub fn new(injector: CodeInjector, registry: ExecutionRegistryConfigFile) -> Self {
        Self { injector, registry }
    }

    pub fn create_field_resolver_executor(&self, config_data: FieldEntryConfig, schema: EngineSchema) -> FieldResolverExecutor { todo!("translate CallExpression at Kotlin line 1453") }

    pub fn create_node_resolver_executor(&self, config_data: NodeEntryConfig, schema: EngineSchema) -> NodeResolverExecutor {
        todo!("map exception to Result at Kotlin line 1461");
    }
}
