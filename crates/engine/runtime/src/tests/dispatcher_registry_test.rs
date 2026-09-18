// Draft only. Source core/engine/runtime/src/test/kotlin/viaduct/engine/runtime/DispatcherRegistryTest.kt
use std::collections::{HashMap, HashSet};
use vd_shared_bootstrap::execution_registry::ExecutionRegistryConfigFile;
use vd_shared_bootstrap::execution_registry::FieldEntryConfig;
use vd_shared_bootstrap::execution_registry::KOTLIN_API_NAME;
use vd_shared_bootstrap::execution_registry::NodeEntryConfig;
use vd_engine_api::engine_schema::EngineSchema;
use vd_engine_api::required_selection_set::RequiredSelectionSet;
use vd_engine_api::resolver_metadata::ResolverMetadata;
use vd_engine_api::module_config_source::ModuleConfigSource;
use vd_engine_api::tests::engine_test_module::EngineTestModule;
use vd_engine_api::tests::mocks::MockCheckerExecutor;
use vd_engine_api::tests::mocks::MockCheckerExecutorFactory;
use vd_engine_api::tests::mock_executors::MockExecutorCodeInjector;
use vd_engine_api::tests::mocks::MockFieldBatchResolverExecutor;
use vd_engine_api::tests::mocks::MockFieldUnbatchedResolverExecutor;
use vd_engine_api::tests::mocks::MockNodeBatchResolverExecutor;
use vd_engine_api::tests::mocks::MockNodeUnbatchedResolverExecutor;
use vd_engine_api::tests::mocks::MockTenantModuleBootstrapper;
use vd_engine_api::tests::mocks::Samples;
use vd_engine_api::tests::mocks::create_engine_object_data;
use vd_engine_api::tests::mocks::create_schema_with_wiring;
use vd_engine_api::tests::mocks::to_dispatcher_registry_factory;
use vd_engine_api::selections_parser::SelectionsParser;
use vd_engine_api::checker_executor_factory::CheckerExecutorFactory;
use vd_engine_api::executor_factory::ExecutorFactory;
use vd_engine_api::field_resolver_executor::FieldResolverExecutor;
use vd_engine_api::node_resolver_executor::NodeResolverExecutor;
use vd_engine_api::proxy_resolver_factory::ProxyResolverFactory;
use vd_engine_api::tenant_module_exception::TenantModuleException;
use crate::instrumented_node_resolver_dispatcher::InstrumentedNodeResolverDispatcher;
use crate::executor_validator::ExecutorValidatorContext;
use crate::dispatcher_registry_factory::StandardDispatcherRegistryFactory;
use crate::validator::Validator;
use vd_service_api::code_injector::CodeInjector;
use vd_service_api::input_stream_source::InputStreamSource;
use vd_service_api::tenant_module_injector_factory::TenantModuleInjectorFactory;

// Kotlin line 55
pub struct DispatcherRegistryTest {
    modules: Vec<MockTenantModuleBootstrapper>,
    checker_executor_factory: MockCheckerExecutorFactory,
}

impl DispatcherRegistryTest {
    pub fn new() -> Self {
        Self { modules: todo!("derive property at Kotlin line 57"), checker_executor_factory: todo!("derive property at Kotlin line 58") }
    }

    pub fn set_up(&self) {
        self.modules = vec![Samples::mock_tenant_module];
        self.checker_executor_factory = MockCheckerExecutorFactory::new(map_of(todo!("translate BinaryExpression at Kotlin line 66"), todo!("translate BinaryExpression at Kotlin line 76")), map_of(todo!("translate BinaryExpression at Kotlin line 79")));
    }

    fn create_dispatcher_registry(&self) -> Inferred { todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 92") }

    pub fn test_successful_injection_of_dispatcher(&self) { todo!("translate CallExpression at Kotlin line 106") }

    pub fn test_dispatcher_registry_get_type_checker_executor(&self) {
        let dispatcher_registry = create_dispatcher_registry();
        assert_eq!(None, dispatcher_registry.get_type_checker_dispatcher("Other".to_owned()));
        assert_null(dispatcher_registry.get_type_checker_dispatcher("TestType".to_owned()));
        assert_not_null(dispatcher_registry.get_type_checker_dispatcher("TestNode".to_owned()));
    }

    pub fn test_dispatcher_registry_get_node_resolver_dispatcher(&self) {
        let dispatcher_registry = create_dispatcher_registry();
        assert_eq!(None, dispatcher_registry.get_node_resolver_dispatcher("Other".to_owned()));
        assert_eq!(None, dispatcher_registry.get_node_resolver_dispatcher("TestType".to_owned()));
        let node_resolver = dispatcher_registry.get_node_resolver_dispatcher("TestNode".to_owned());
        assert!(node_resolver != None);
    }

    pub fn test_dispatcher_registry_get_required_selection_set(&self) {
        let dispatcher_registry = create_dispatcher_registry();
        assert_eq!(vec![], dispatcher_registry.get_required_selection_sets_for_field("Missing".to_owned(), "missing".to_owned()));
        let required = dispatcher_registry.get_required_selection_sets_for_field("TestType".to_owned(), "parameterizedField".to_owned());
        assert!(required.is_not_empty());
        assert_eq!(1, required.len());
        assert!(AstPrinter::print_ast_compact(required[0].selections.to_document())::contains("fragment _ on TestType".to_owned()));
    }

    pub fn test_get_required_selection_set_combined_with_field_checker_rss(&self) {
        let dispatcher_registry = create_dispatcher_registry();
        let rss = dispatcher_registry.get_required_selection_sets_for_field("TestType".to_owned(), "aField".to_owned());
        assert!(rss.is_not_empty());
        assert_eq!(1, rss.len());
        assert_eq!("TestType".to_owned(), rss[0].selections.type_name);
        assert!(AstPrinter::print_ast_compact(rss[0].selections.to_document())::contains("{dField}".to_owned()));
    }

    pub fn test_get_required_selection_sets_for_type_includes_type_checker_rss(&self) {
        let dispatcher_registry = create_dispatcher_registry();
        let rss = dispatcher_registry.get_required_selection_sets_for_type("TestNode".to_owned());
        assert!(rss.is_not_empty());
        assert_eq!(1, rss.len());
        assert_eq!("TestNode".to_owned(), rss[0].selections.type_name);
        assert!(AstPrinter::print_ast_compact(rss[0].selections.to_document())::contains("{id}".to_owned()));
    }

    pub fn invokes_validator(&self) {
        MockValidator::new()::todo!("translate CallExpression at Kotlin line 206");
    }

    pub fn bootstraps_subset_of_bootstrappable_tenants(&self) {
        let empty_module = todo!("translate CallExpression at Kotlin line 215");
        let module_with_resolvers = todo!("translate CallExpression at Kotlin line 216");
        let wiring = MockValidator::new()::todo!("translate CallExpression at Kotlin line 224");
        assert_eq!(5, wiring.field_resolver_dispatchers.len());
    }

    pub fn test_node_batch_resolver_integration(&self) {
        let dispatcher_registry = create_dispatcher_registry();
        let batch_node_resolver = dispatcher_registry.get_node_resolver_dispatcher("TestBatchNode".to_owned());
        assert_not_null(batch_node_resolver);
    }

    pub fn registry_entries_naming_off_schema_coordinates_are_filtered_out(&self) {
        let module = todo!("translate CallExpression at Kotlin line 241");
        let narrower_schema = create_schema_with_wiring(todo!("translate StringTemplateExpression at Kotlin line 245").trim_indent());
        let registry = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 255");
        assert_eq!(0, registry.field_resolver_dispatchers.len());
        assert_null(registry.get_field_resolver_dispatcher("TestType".to_owned(), "aField".to_owned()));
    }

    pub fn test_success_creation_of_executors(&self) { todo!("translate CallExpression at Kotlin line 263") }

    pub fn handles_tenant_module_exception_gracefully(&self) {
        let throwing_module = ModuleConfigSource::from(InputStreamSource::from_string(ExecutionRegistryConfigFile::to_json(ExecutionRegistryConfigFile::new("1".to_owned(), todo!("translate ClassLiteralExpression at Kotlin line 285").java.name, "test/throwing".to_owned(), KOTLIN_API_NAME, vec![FieldEntryConfig::new("Query".to_owned(), "foo".to_owned(), false, false, "throwing".to_owned(), HashMap::new())])), "throwing".to_owned()));
        let working_module: EngineTestModule = Samples::mock_tenant_module::to_engine_test_module();
        let registry = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 305");
        assert_eq!(6, registry.field_resolver_dispatchers.len());
        assert_null(registry.get_field_resolver_dispatcher("Query".to_owned(), "foo".to_owned()));
    }

    pub fn field_resolver_collision_across_tenants_fails_bootstrap(&self) {
        let module1 = MockTenantModuleBootstrapper::new(Samples::test_schema, vec![todo!("translate BinaryExpression at Kotlin line 321")]);
        let module2 = MockTenantModuleBootstrapper::new(Samples::test_schema, vec![todo!("translate BinaryExpression at Kotlin line 327")]);
        let exception = todo!("translate CallExpression at Kotlin line 331");
        assert!(todo!("translate PostfixExpression at Kotlin line 335").contains("Duplicate field resolver for TestType.aField".to_owned()));
        assert!(todo!("translate PostfixExpression at Kotlin line 336").contains("test/tenant0".to_owned()));
        assert!(todo!("translate PostfixExpression at Kotlin line 337").contains("test/tenant1".to_owned()));
        assert!(todo!("translate PostfixExpression at Kotlin line 338").contains("first-field-resolver".to_owned()));
        assert!(todo!("translate PostfixExpression at Kotlin line 339").contains("second-field-resolver".to_owned()));
    }

    pub fn node_resolver_collision_across_ap_is_of_one_tenant_fails_bootstrap(&self) {
        let module = EngineTestModule::new(Samples::test_schema, vec![todo!("translate BinaryExpression at Kotlin line 346")]);
        let config = module.build_execution_registry_config_file("test/shared".to_owned());
        let sources = vec!["first_api".to_owned(), "second_api".to_owned()].todo!("translate CallExpression at Kotlin line 349");
        let exception = todo!("translate CallExpression at Kotlin line 355");
        assert!(todo!("translate PostfixExpression at Kotlin line 364").contains("Duplicate node resolver for TestNode".to_owned()));
        assert!(todo!("translate PostfixExpression at Kotlin line 365").contains("test/shared".to_owned()));
        assert!(todo!("translate PostfixExpression at Kotlin line 366").contains("first_api".to_owned()));
        assert!(todo!("translate PostfixExpression at Kotlin line 367").contains("second_api".to_owned()));
        assert_eq!(2, Regex::new("Node:TestNode".to_owned())::find_all(todo!("translate PostfixExpression at Kotlin line 368"))::count());
    }

    pub fn collisions_on_coordinates_absent_from_the_schema_are_filtered_out(&self) {
        let module = MockTenantModuleBootstrapper::new(Samples::test_schema, vec![todo!("translate BinaryExpression at Kotlin line 375")], vec![todo!("translate BinaryExpression at Kotlin line 376")]);
        let schema = create_schema_with_wiring("extend type Query { value: String }".to_owned());
        let registry = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 380");
        assert_eq!(0, registry.field_resolver_dispatchers.len());
        assert_eq!(0, registry.node_resolver_dispatchers.len());
    }

    pub fn checker_executors_only_created_for_existing_resolvers(&self) {
        let checker_factory = MockCheckerExecutorFactory::new(map_of(todo!("translate BinaryExpression at Kotlin line 389")), map_of(todo!("translate BinaryExpression at Kotlin line 391"), todo!("translate BinaryExpression at Kotlin line 392")));
        let registry = dispatcher_registry_factory(vec![Samples::mock_tenant_module], Validator::unvalidated, checker_factory).create(Samples::test_schema);
        assert_null(registry.get_field_checker_dispatcher("NonExistentType".to_owned(), "nonExistentField".to_owned()));
        assert_null(registry.get_type_checker_dispatcher("NonExistentNode".to_owned()));
        assert_not_null(registry.get_type_checker_dispatcher("TestNode".to_owned()));
    }

    pub fn batch_resolver_wrapping_in_node_resolver_dispatcher_impl(&self) {
        let registry = dispatcher_registry_factory(vec![Samples::mock_tenant_module], Validator::unvalidated, MockCheckerExecutorFactory::new()).create(Samples::test_schema);
        let batch_resolver = registry.get_node_resolver_dispatcher("TestBatchNode".to_owned());
        batch_resolver.should_be_instance_of();
        let instrumented_dispatcher = batch_resolver;
        let node_dispatcher = instrumented_dispatcher.dispatcher.should_be_instance_of();
        assert!(node_dispatcher.is_batching);
    }

    pub fn engine2_preserves_executor_batching_capability_in_field_and_node_dispatchers(&self) {
        let validator = MockValidator::new();
// REVIEW excluded engine selector:         let registry = dispatcher_registry_factory(vec![Samples::mock_tenant_module], validator, MockCheckerExecutorFactory::new(), MockFlagManager::create(FlagManager::flags::engine2_enabled)).create(Samples::test_schema);
        let field_dispatcher = registry.get_field_resolver_dispatcher("TestType".to_owned(), "batchField".to_owned());
        field_dispatcher.should_be_instance_of();
        assert!(field_dispatcher.is_batching);
        let node_dispatcher = registry.get_node_resolver_dispatcher("TestBatchNode".to_owned());
        node_dispatcher.should_be_instance_of();
        let node_dispatcher_impl = node_dispatcher.dispatcher.should_be_instance_of();
        assert!(node_dispatcher_impl.is_batching);
        assert!(todo!("translate PostfixExpression at Kotlin line 437").field_resolver_executors.get_value(todo!("translate BinaryExpression at Kotlin line 437")).is_batching);
        assert!(todo!("translate PostfixExpression at Kotlin line 438").node_resolver_executors.get_value("TestBatchNode".to_owned()).is_batching);
    }

    pub fn empty_tenant_modules_handling(&self) {
        let registry = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 443");
        assert_eq!(0, registry.field_resolver_dispatchers.len());
        assert_eq!(0, registry.node_resolver_dispatchers.len());
    }

    pub fn multiple_tenant_modules_with_mixed_resolver_types(&self) {
        let module1 = todo!("translate CallExpression at Kotlin line 451");
        let module2 = todo!("translate CallExpression at Kotlin line 463");
        let registry = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 479");
        assert_eq!(2, registry.field_resolver_dispatchers.len());
        assert_not_null(registry.get_field_resolver_dispatcher("TestType".to_owned(), "aField".to_owned()));
        assert_not_null(registry.get_field_resolver_dispatcher("TestType".to_owned(), "bIntField".to_owned()));
        assert_eq!(2, registry.node_resolver_dispatchers.len());
        assert_not_null(registry.get_node_resolver_dispatcher("TestNode".to_owned()));
        assert_not_null(registry.get_node_resolver_dispatcher("TestBatchNode".to_owned()));
        let batch_node_dispatcher = registry.get_node_resolver_dispatcher("TestBatchNode".to_owned());
        batch_node_dispatcher.should_be_instance_of();
        let instrumented_dispatcher = batch_node_dispatcher;
        instrumented_dispatcher.dispatcher.should_be_instance_of();
    }

    pub fn node_resolver_and_batch_resolver_do_not_conflict(&self) {
        let module_with_both = todo!("translate CallExpression at Kotlin line 499");
        let registry = dispatcher_registry_factory(vec![module_with_both], Validator::unvalidated, MockCheckerExecutorFactory::new()).create(Samples::test_schema);
        let regular_resolver = registry.get_node_resolver_dispatcher("TestNode".to_owned());
        let batch_resolver = registry.get_node_resolver_dispatcher("TestBatchNode".to_owned());
        assert_not_null(regular_resolver);
        assert_not_null(batch_resolver);
    }

    pub fn do_not_register_checkers_for_introspection_types_or_fields(&self) {
        let checker_factory = MockCheckerExecutorFactory::new();
        let registry = dispatcher_registry_factory(vec![Samples::mock_tenant_module], Validator::unvalidated, checker_factory).create(Samples::test_schema);
        assert_null(registry.get_type_checker_dispatcher("__Schema".to_owned()));
        assert_null(registry.get_field_checker_dispatcher("__Type".to_owned(), "kind".to_owned()));
        assert_null(registry.get_field_checker_dispatcher("__Field".to_owned(), "name".to_owned()));
        assert_null(registry.get_field_checker_dispatcher("TestType".to_owned(), "__typename".to_owned()));
        assert_null(registry.get_field_checker_dispatcher("Query".to_owned(), "__typename".to_owned()));
        assert_null(registry.get_field_checker_dispatcher("Query".to_owned(), "__schema".to_owned()));
    }

    pub fn proxy_field_executor_replaces_original_field_executor_at_bootstrap(&self) {
        let proxy_factory = todo!("translate ObjectLiteralExpression at Kotlin line 551");
        let registry = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 560");
        assert!(registry.field_resolver_dispatchers.values.is_not_empty());
        assert!(registry.field_resolver_dispatchers.values.todo!("translate CallExpression at Kotlin line 568"));
    }

    pub fn proxy_node_executor_replaces_original_node_executor_at_bootstrap(&self) {
        let proxy_factory = todo!("translate ObjectLiteralExpression at Kotlin line 573");
        let registry = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 582");
        assert!(registry.node_resolver_dispatchers.values.is_not_empty());
        assert!(registry.node_resolver_dispatchers.values.todo!("translate CallExpression at Kotlin line 590"));
    }

    pub fn dispatcher_registry_factory_finalizes_the_injector_factory_even_with_no_config_sources(&self) {
        let injector_factory = RecordingTenantModuleInjectorFactory::new();
        StandardDispatcherRegistryFactory::new(vec![], injector_factory, Validator::unvalidated, self.checker_executor_factory)::create(Samples::test_schema);
        assert_eq!(0, injector_factory.bootstrap_calls);
        assert_eq!(1, injector_factory.on_bootstrap_complete_calls);
    }
}

pub struct DispatcherRegistryTest_Companion {

}

impl DispatcherRegistryTest_Companion {
    pub fn new() -> Self {
        Self {  }
    }

// REVIEW excluded engine selector:     fn dispatcher_registry_factory(&self, modules: Vec<MockTenantModuleBootstrapper>, validator: Validator<ExecutorValidatorContext>, checker_executor_factory: CheckerExecutorFactory, proxy_resolver_factory: ProxyResolverFactory, flag_manager: FlagManager) -> Inferred { modules.to_dispatcher_registry_factory(validator, checker_executor_factory, proxy_resolver_factory, flag_manager) }
}

pub struct DispatcherRegistryTest_MockValidator {
    pub arg: Option<ExecutorValidatorContext>,
}

impl DispatcherRegistryTest_MockValidator {
    pub fn new() -> Self {
        Self { arg: None }
    }

    pub fn validate(&self, t: ExecutorValidatorContext) {
        self.arg = t;
    }
}

// Kotlin line 609
pub struct RecordingTenantModuleInjectorFactory {
    pub bootstrap_calls: i32,
    pub on_bootstrap_complete_calls: i32,
}

impl RecordingTenantModuleInjectorFactory {
    pub fn new() -> Self {
        Self { bootstrap_calls: 0, on_bootstrap_complete_calls: 0 }
    }

    pub async fn bootstrap(&self, tenant_name: String, tenant_bootstrap_class: Option<Class<KotlinAny>>) -> CodeInjector {
        self.bootstrap_calls += 1;
        return CodeInjector::naive;
    }

    pub async fn on_bootstrap_complete(&self) {
        self.on_bootstrap_complete_calls += 1;
    }
}

// Kotlin line 627
pub struct ThrowingExecutorFactory {
    pub code_injector: CodeInjector,
    pub registry: ExecutionRegistryConfigFile,
}

impl ThrowingExecutorFactory {
    pub fn new(code_injector: CodeInjector, registry: ExecutionRegistryConfigFile) -> Self {
        Self { code_injector, registry }
    }

    pub fn create_field_resolver_executor(&self, config_data: FieldEntryConfig, schema: EngineSchema) -> FieldResolverExecutor { todo!("map exception to Result at Kotlin line 635") }

    pub fn create_node_resolver_executor(&self, config_data: NodeEntryConfig, schema: EngineSchema) -> NodeResolverExecutor { todo!("map exception to Result at Kotlin line 640") }
}
