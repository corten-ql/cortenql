// Draft only. Source core/engine/wiring/src/test/kotlin/viaduct/engine/EngineFactoryTest.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::engine_graph_ql_java_compat::EngineGraphQLJavaCompat;
use vd_engine_api::engine::Engine;
use vd_engine_api::engine_execution_context::EngineExecutionContext;
use vd_engine_api::engine_object_data::EngineObjectData;
use vd_engine_api::engine_schema::EngineSchema;
use vd_engine_api::execution_input::ExecutionInput;
use vd_engine_api::engine_schema::FullSchema;
use vd_engine_api::incremental_execution_result::IncrementalExecutionResult;
use vd_engine_api::resolver_metadata::ResolverMetadata;
use vd_engine_api::resolver_metadata::ResolverType;
use vd_engine_api::resolver_instrumentation_context::ResolverInstrumentationContext;
use vd_engine_api::viaduct_resolver_instrumentation::ViaductResolverInstrumentation;
use vd_engine_api::tests::engine_test_module::EngineTestModule;
use vd_engine_api::tests::mocks::MockFieldBatchResolverExecutor;
use vd_engine_api::tests::mocks::MockFieldUnbatchedResolverExecutor;
use vd_engine_api::tests::mocks::create_engine_object_data;
use vd_engine_api::tests::mocks::create_schema_with_wiring;
use vd_engine_api::tests::feature_test::run_standard_viaduct_feature_test;
use vd_engine_api::field_resolver_executor::FieldResolverExecutor;
use vd_engine_api::node_resolver_executor::NodeResolverExecutor;
use vd_engine_runtime::dispatcher_registry::DispatcherRegistry;
use vd_engine_runtime::field_resolver_dispatcher_impl::FieldResolverDispatcherImpl;
use vd_engine_runtime::node_resolver_dispatcher_impl::NodeResolverDispatcherImpl;
use vd_engine_runtime::composite_local_context::CompositeLocalContext;
use vd_engine_runtime::default_coroutine_interop::DefaultCoroutineInterop;
use vd_engine_runtime::instrumented_node_resolver_dispatcher::InstrumentedNodeResolverDispatcher;

// Kotlin line 56
pub struct EngineFactoryTest {
    batch_resolver_schema: Inferred,
}

impl EngineFactoryTest {
    pub fn new() -> Self {
        Self { batch_resolver_schema: create_schema_with_wiring(todo!("translate StringTemplateExpression at Kotlin line 371").trim_indent()) }
    }

    pub fn shared_harness_selects_and_executes_the_requested_engine(&self, engine2_enabled: bool) {
        todo!("translate CallExpression at Kotlin line 60").todo!("translate CallExpression at Kotlin line 62");
    }

    pub fn engine2_instances_from_one_factory_share_one_lowered_full_schema(&self) {
        let lowered = vec![];
        let config = EngineConfiguration::default::copy(MockFlagManager::for_engine(true), todo!("translate CallExpression at Kotlin line 76"));
        let registry = DispatcherRegistry::Impl::new(vec!["value".to_owned(), "secret".to_owned()].todo!("translate CallExpression at Kotlin line 82"), HashMap::new(), HashMap::new(), HashMap::new());
        let full_schema = FullSchema::new(create_schema_with_wiring("extend type Query { value: String secret: String }".to_owned()));
        let scoped_schema = create_schema_with_wiring("extend type Query { value: String }".to_owned());
        let factory = EngineFactory::new(full_schema, config, registry);
        factory.create(full_schema);
        factory.create(scoped_schema);
        assert_eq!(2, lowered.len());
        assert_same(full_schema.schema, lowered[0].graph_ql_schema);
        assert_same(lowered[0], lowered[1]);
    }

    pub fn legacy_engines_are_created_without_lowering_the_full_schema(&self) {
        let unlowerable = create_schema_with_wiring("extend type Query { _viaduct_internal__value: String }".to_owned());
        let factory = EngineFactory::new(FullSchema::new(unlowerable));
// REVIEW excluded engine selector:         assert_instance_of(todo!("translate ClassLiteralExpression at Kotlin line 108").java, factory.create(EngineKind::current, unlowerable));
        todo!("translate CallExpression at Kotlin line 109");
    }

    pub fn engine2_rejects_a_lowered_schema_built_from_another_full_schema(&self) {
        let schema = create_schema_with_wiring("extend type Query { value: String }".to_owned());
        let other = create_schema_with_wiring("extend type Query { value: String }".to_owned());
        let config = EngineConfiguration::default;
        todo!("translate CallExpression at Kotlin line 118");
    }

// REVIEW excluded engine selector:     pub fn incremental_capability_follows_the_configured_engine(&self, engine2: bool) {
// REVIEW excluded engine selector:         let flags = MockFlagManager::for_engine(engine2);
        let schema = create_schema_with_wiring("extend type Query { value: String }".to_owned());
        let registry = DispatcherRegistry::Impl::new(map_of(todo!("translate BinaryExpression at Kotlin line 138")), HashMap::new(), HashMap::new(), HashMap::new());
        let engine = EngineFactory::new(FullSchema::new(schema), EngineConfiguration::default::copy(flags), registry)::create(schema);
// REVIEW excluded engine selector:         assert_eq!(!engine2, engine.supports_incremental_execution);
    }

// REVIEW excluded engine selector:     pub fn engines_forward_field_and_node_batch_invocations_to_instrumentation_even_when_resolvers_fail(&self, engine2: bool) {
        let batches = ConcurrentLinkedQueue::new();
        let field_metadata = ResolverMetadata::for_modern("BatchField".to_owned());
        let node_metadata = ResolverMetadata::for_modern("BatchNode".to_owned(), ResolverType::node);
// REVIEW excluded engine selector:         let engine = create_engine_with_batch_resolvers(engine2, batches, todo!("translate LambdaExpression at Kotlin line 162"), todo!("translate LambdaExpression at Kotlin line 166"));
        let result = execute_query(engine, "{ value user { name } }".to_owned());
        assert_eq!(2, result.errors.len());
        assert_eq!(vec![todo!("translate BinaryExpression at Kotlin line 175")], batches.todo!("translate CallExpression at Kotlin line 175"));
        assert_eq!(vec![todo!("translate BinaryExpression at Kotlin line 176")], batches.todo!("translate CallExpression at Kotlin line 176"));
        assert_eq!(2, batches.len());
    }

// REVIEW excluded engine selector:     pub fn engines_forward_field_and_node_batch_invocations_to_instrumentation_on_success(&self, engine2: bool) {
        let batches = ConcurrentLinkedQueue::new();
        let field_metadata = ResolverMetadata::for_modern("BatchField".to_owned());
        let node_metadata = ResolverMetadata::for_modern("BatchNode".to_owned(), ResolverType::node);
// REVIEW excluded engine selector:         let engine = create_engine_with_batch_resolvers(engine2, batches, todo!("translate LambdaExpression at Kotlin line 190"), todo!("translate LambdaExpression at Kotlin line 194"));
        let result = execute_query(engine, "{ value user { name } }".to_owned());
        assert!(result.errors.is_empty());
        assert_eq!(map_of(todo!("translate BinaryExpression at Kotlin line 204"), todo!("translate BinaryExpression at Kotlin line 204")), result.get_data());
        assert_eq!(vec![todo!("translate BinaryExpression at Kotlin line 207")], batches.todo!("translate CallExpression at Kotlin line 207"));
        assert_eq!(vec![todo!("translate BinaryExpression at Kotlin line 208")], batches.todo!("translate CallExpression at Kotlin line 208"));
        assert_eq!(2, batches.len());
    }

    pub fn engine2_returns_complete_results_for_ordinary_and_deferred_queries(&self, incremental_execution: bool, query: String) {
        let schema = create_schema_with_wiring("extend type Query { value: String }".to_owned());
// REVIEW excluded engine selector:         let config = EngineConfiguration::default::copy(MockFlagManager::create(FlagManager::flags::engine2_enabled));
        let dispatcher_registry = DispatcherRegistry::Impl::new(map_of(todo!("translate BinaryExpression at Kotlin line 235")), HashMap::new(), HashMap::new(), HashMap::new());
        let engine = EngineFactory::new(FullSchema::new(schema), config, dispatcher_registry)::create(schema);
        assert_instance_of(todo!("translate ClassLiteralExpression at Kotlin line 248").java, engine);
        let execution = DefaultCoroutineInterop::todo!("translate CallExpression at Kotlin line 249");
        let result = todo!("translate TryExpression at Kotlin line 252");
        assert_false(todo!("translate IsExpression at Kotlin line 257"));
        assert_eq!(map_of(todo!("translate BinaryExpression at Kotlin line 258"), todo!("translate BinaryExpression at Kotlin line 258")), result.get_data());
        assert!(result.errors.is_empty());
    }

    pub fn engine_selection_preserves_graph_ql_java_compatibility(&self, engine2_enabled: bool, legacy_context: String, null_request_context: bool) { todo!("translate CallExpression at Kotlin line 280") }

    pub fn engine2_uses_legacy_request_context_without_a_compatible_local_context(&self, local_context: String) { todo!("translate CallExpression at Kotlin line 315") }

    fn create_compatibility_engine(&self, schema: EngineSchema, engine2_enabled: bool, request_context: Option<KotlinAny>) -> Engine {
        let config = EngineConfiguration::default::copy(if engine2_enabled {
            DispatcherResolverRegistryFactory;
        } else {
            todo!("translate CallExpression at Kotlin line 348");
        }, todo!("translate ObjectLiteralExpression at Kotlin line 350"));
        let dispatcher_registry = DispatcherRegistry::Impl::new(map_of(todo!("translate BinaryExpression at Kotlin line 356")), HashMap::new(), HashMap::new(), HashMap::new());
        return EngineFactory::new(FullSchema::new(schema), config, dispatcher_registry)::create(schema);
    }

// REVIEW excluded engine selector:     fn create_engine_with_batch_resolvers(&self, engine2: bool, batch_invocations: MutableCollection<(ResolverMetadata, i32)>, resolve_value_batch: Box<dyn Fn(Vec<Selector>, ResolverInstrumentationContext) -> HashMap<Selector, Result<Option<KotlinAny>>>>, resolve_user_node_batch: Box<dyn Fn(Vec<Selector>, ResolverInstrumentationContext) -> HashMap<Selector, Result<EngineObjectData>>>) -> Engine {
        let expected_state = todo!("translate ObjectLiteralExpression at Kotlin line 383");
        let instrumentation = todo!("translate ObjectLiteralExpression at Kotlin line 384");
        let registry = DispatcherRegistry::Impl::new(map_of(todo!("translate BinaryExpression at Kotlin line 398"), todo!("translate BinaryExpression at Kotlin line 399"), todo!("translate BinaryExpression at Kotlin line 404"), todo!("translate BinaryExpression at Kotlin line 413")), map_of(todo!("translate BinaryExpression at Kotlin line 423")), HashMap::new(), HashMap::new());
// REVIEW excluded engine selector:         return EngineFactory::new(FullSchema::new(self.batch_resolver_schema), EngineConfiguration::default::copy(if engine2 { MockFlagManager::create(FlagManager::flags::engine2_enabled) } else { FlagManager::disabled }, instrumentation), registry)::create(self.batch_resolver_schema);
    }

    fn user_object_data(&self, name: String) -> Inferred { create_engine_object_data(self.batch_resolver_schema.schema.get_object_type("User".to_owned()), map_of(todo!("translate BinaryExpression at Kotlin line 454"))) }

    fn execute_query(&self, engine: Engine, query: String) -> ExecutionResult {
        let execution = DefaultCoroutineInterop::todo!("translate CallExpression at Kotlin line 460");
        return todo!("translate TryExpression at Kotlin line 463");
    }
}
