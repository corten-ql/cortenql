// Draft only. Source core/engine/runtime/src/test/kotlin/viaduct/engine/runtime/EngineExecutionContextExtensionsTest.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::complete_selection_set_options::CompleteSelectionSetOptions;
use vd_engine_api::coordinate::Coordinate;
use vd_engine_api::engine::Engine;
use vd_engine_api::engine_execution_context::EngineExecutionContext;
use vd_engine_api::engine_object_data::EngineObjectData;
use vd_engine_api::engine_schema::EngineSchema;
use vd_engine_api::engine_selection_set::EngineSelectionSet;
use vd_engine_api::engine_schema::FullSchema;
use vd_engine_api::node_reference::NodeReference;
use vd_engine_api::required_selection_set::RequiredSelectionSet;
use vd_engine_api::resolve_selection_set_options::ResolveSelectionSetOptions;
use vd_engine_api::root_field_reference::RootFieldReference;
use crate::tests::execution_test_helpers::ExecutionTestHelpers;
use crate::tests::context_mocks::ContextMocks;
use vd_service_api::global_id_codec::GlobalIDCodec;

// Kotlin line 40
pub struct EngineExecutionContextExtensionsTest {
    test_schema: Inferred,
}

impl EngineExecutionContextExtensionsTest {
    pub fn new() -> Self {
        Self { test_schema: ExecutionTestHelpers::create_schema(todo!("translate StringTemplateExpression at Kotlin line 42").trim_indent(), HashMap::new()) }
    }

// REVIEW excluded engine selector:     fn create_context(&self, schema: EngineSchema, dispatcher_registry: DispatcherRegistry, flag_manager: FlagManager) -> EngineExecutionContextImpl {
// REVIEW excluded engine selector:         return ContextMocks::new(schema, dispatcher_registry, flag_manager)::engine_execution_context_impl;
    }

    pub fn field_rss_origin_filtering_kill_switch_enabled_delegates_to_impl(&self) {
// REVIEW excluded engine selector:         let context: EngineExecutionContext = create_context(MockFlagManager::create(FlagManager::flags::killswitch_field_rss_origin_filtering));
        let impl_ = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 68");
        assert_eq!(impl_.field_rss_origin_filtering_kill_switch_enabled, context.field_rss_origin_filtering_kill_switch_enabled);
    }

    pub fn field_rss_origin_filtering_kill_switch_enabled_delegates_through_internal_wrapper(&self) {
// REVIEW excluded engine selector:         let delegate_impl = create_context(MockFlagManager::create(FlagManager::flags::killswitch_field_rss_origin_filtering));
        let wrapped_context: EngineExecutionContext = todo!("translate ObjectLiteralExpression at Kotlin line 78");
        assert!(wrapped_context.field_rss_origin_filtering_kill_switch_enabled);
    }

    pub fn dispatcher_registry_delegates_to_impl(&self) {
        let test_dispatcher_registry = DispatcherRegistry::Impl::new(HashMap::new(), HashMap::new(), HashMap::new(), HashMap::new());
        let context: EngineExecutionContext = create_context(test_dispatcher_registry);
        assert_same(test_dispatcher_registry, context.dispatcher_registry);
    }

    pub fn resolver_instrumentation_delegates_to_impl(&self) {
        let context: EngineExecutionContext = create_context();
        let impl_ = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 101");
        assert_same(impl_.resolver_instrumentation, context.resolver_instrumentation);
    }

    pub fn data_fetching_environment_getter_returns_null_initially(&self) {
        let context: EngineExecutionContext = create_context();
        assert_null(context.data_fetching_environment);
    }

    pub fn data_fetching_environment_setter_and_getter_work_correctly(&self) {
        let context: EngineExecutionContext = create_context();
        let mock_dfe = mockk(true);
        context.data_fetching_environment = mock_dfe;
        assert_same(mock_dfe, context.data_fetching_environment);
    }

    pub fn field_scope_supplier_delegates_to_impl(&self) {
        let context: EngineExecutionContext = create_context();
        let impl_ = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 126");
        assert_same(impl_.field_scope_supplier, context.field_scope_supplier);
    }

    pub fn set_execution_handle_sets_the_internal_handle(&self) {
        let context: EngineExecutionContext = create_context();
        let mock_handle = mockk();
        assert_null(context.execution_handle);
        context.set_execution_handle(mock_handle);
        assert_same(mock_handle, context.execution_handle);
    }

    pub fn set_execution_handle_can_set_handle_to_null(&self) {
        let context: EngineExecutionContext = create_context();
        let mock_handle = mockk();
        context.set_execution_handle(mock_handle);
        assert_same(mock_handle, context.execution_handle);
        context.set_execution_handle(None);
        assert_null(context.execution_handle);
    }

    pub fn copy_creates_new_instance_with_same_properties(&self) {
        let context: EngineExecutionContext = create_context();
        let impl_ = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 156");
        let copied = context.copy();
        assert_not_same(context, copied);
        assert_same(impl_.full_schema, copied.full_schema);
        assert_same(impl_.scoped_schema, copied.scoped_schema);
        assert_same(impl_.active_schema, copied.active_schema);
        assert_same(impl_.dispatcher_registry, copied.dispatcher_registry);
        assert_same(impl_.resolver_instrumentation, copied.resolver_instrumentation);
        assert_eq!(impl_.field_rss_origin_filtering_kill_switch_enabled, copied.field_rss_origin_filtering_kill_switch_enabled);
    }

    pub fn copy_preserves_execution_handle(&self) {
        let context: EngineExecutionContext = create_context();
        let mock_handle = mockk();
        context.set_execution_handle(mock_handle);
        let copied = context.copy();
        assert_same(mock_handle, copied.execution_handle);
    }

    pub fn copy_with_active_schema_override(&self) {
        let context: EngineExecutionContext = create_context();
        let new_schema = ExecutionTestHelpers::create_schema("type Query { baz: String }".to_owned(), HashMap::new());
        let copied = context.copy(new_schema);
        assert_same(new_schema, copied.active_schema);
        assert_not_same(context.active_schema, copied.active_schema);
    }

    pub fn copy_with_field_scope_supplier_override(&self) {
        let context: EngineExecutionContext = create_context();
        let new_field_scope = EngineExecutionContextImpl::FieldExecutionScopeImpl::new(map_of(todo!("translate BinaryExpression at Kotlin line 198")), map_of(todo!("translate BinaryExpression at Kotlin line 199")));
        let new_supplier = todo!("translate CallExpression at Kotlin line 201");
        let copied = context.copy(new_supplier);
        assert_same(new_field_scope, copied.field_scope);
    }

    pub fn copy_with_data_fetching_environment_override(&self) {
        let context: EngineExecutionContext = create_context();
        let mock_dfe = mockk(true);
        let copied = context.copy(mock_dfe);
        assert_same(mock_dfe, copied.data_fetching_environment);
        assert_null(context.data_fetching_environment);
    }

    pub fn has_resolver_returns_false_when_no_resolver_registered(&self) {
        let context: EngineExecutionContext = create_context();
        let result = context.has_resolver("Query".to_owned(), "unregistered".to_owned());
        assert_eq!(false, result);
    }

    pub fn has_resolver_returns_true_when_resolver_is_registered(&self) {
        let mock_resolver = mockk(true);
        let registry = DispatcherRegistry::Impl::new(map_of(todo!("translate BinaryExpression at Kotlin line 233")), HashMap::new(), HashMap::new(), HashMap::new());
        let context: EngineExecutionContext = create_context(registry);
        assert!(context.has_resolver("Query".to_owned(), "foo".to_owned()));
        assert_eq!(false, context.has_resolver("Query".to_owned(), "bar".to_owned()));
    }

    pub fn extension_throws_when_used_on_non_impl_class(&self) {
        let fake_context = todo!("translate ObjectLiteralExpression at Kotlin line 247");
        let exception = todo!("translate CallExpression at Kotlin line 283");
        assert!(todo!("translate PostfixExpression at Kotlin line 286").contains("Expected Runtime1EngineExecutionContext".to_owned()));
    }
}
