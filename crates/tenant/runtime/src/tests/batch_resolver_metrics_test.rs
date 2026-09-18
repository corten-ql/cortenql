// Draft only. Source core/tenant/runtime/src/test/kotlin/viaduct/tenant/runtime/execution/BatchResolverMetricsTest.kt
use std::collections::{HashMap, HashSet};
use vd_tenant_api::field_value::FieldValue;
use vd_tenant_api::base_field_execution_context::BaseFieldExecutionContext;
use vd_tenant_api::node_execution_context::NodeExecutionContext;
use vd_tenant_api::base_resolvers::BaseBatchedFieldResolver;
use vd_tenant_api::base_resolvers::BaseBatchedNodeResolver;
use vd_tenant_api::base_resolvers::BaseUnbatchedFieldResolver;
use vd_tenant_api::base_resolvers::BaseUnbatchedNodeResolver;
use vd_tenant_api::object_base::ObjectBase;
use vd_engine_wiring::engine_configuration::EngineConfiguration;
use vd_engine_wiring::engine_factory::EngineFactory;
use vd_engine_api::engine::Engine;
use vd_engine_api::execution_input::ExecutionInput;
use vd_engine_api::engine_schema::FullSchema;
use vd_engine_api::resolver_metadata::ResolverMetadata;
use vd_engine_api::resolver_instrumentation_context::ResolverInstrumentationContext;
use vd_engine_api::viaduct_resolver_instrumentation::ViaductResolverInstrumentation;
use vd_engine_api::tests::mocks::MockFieldUnbatchedResolverExecutor;
use vd_engine_api::tests::mocks::MockSchema;
use vd_engine_api::tests::mocks::create_engine_object_data;
use vd_engine_api::tests::mocks::create_schema_with_wiring;
use vd_engine_api::field_resolver_executor::FieldResolverExecutor;
use vd_engine_api::node_resolver_executor::NodeResolverExecutor;
use vd_engine_runtime::dispatcher_registry::DispatcherRegistry;
use vd_engine_runtime::field_resolver_dispatcher_impl::FieldResolverDispatcherImpl;
use vd_engine_runtime::node_resolver_dispatcher_impl::NodeResolverDispatcherImpl;
use vd_engine_runtime::instrumented_node_resolver_dispatcher::InstrumentedNodeResolverDispatcher;
use vd_engine_runtime::tests::context_mocks::ContextMocks;
use vd_engine_runtime::data_loader_extensions::with_invocation_contexts;
use vd_shared_errors::exceptions::TenantResolverException;
use vd_service_api::global_id_codec_default::GlobalIDCodecDefault;
use crate::resolver_execution_context_factory::FieldExecutionContextFactory;
use crate::resolver_execution_context_factory::NodeExecutionContextFactory;

// Kotlin line 52
pub struct BatchResolverMetricsTest {
    batches: Inferred,
    dispatches: Inferred,
    execution_schema: Inferred,
    schema: Inferred,
    context: Inferred,
    state: Inferred,
    instrumentation_context: Inferred,
    field_factory: Inferred,
    node_factory: Inferred,
}

impl BatchResolverMetricsTest {
    pub fn new() -> Self {
        Self { batches: CopyOnWriteArrayList::new(), dispatches: CopyOnWriteArrayList::new(), execution_schema: create_schema_with_wiring("extend type Query { value: String, user: TestNode } type TestNode implements Node { id: ID!, name: String }".to_owned()), schema: MockSchema::mk("type TestNode { id: ID }".to_owned()), context: ContextMocks::new(self.schema)::engine_execution_context, state: todo!("translate ObjectLiteralExpression at Kotlin line 58"), instrumentation_context: ResolverInstrumentationContext::new(todo!("translate ObjectLiteralExpression at Kotlin line 60"), self.state), field_factory: todo!("translate CallExpression at Kotlin line 84"), node_factory: todo!("translate CallExpression at Kotlin line 87") }
    }

    pub fn successful_field_batches_record_once_at_invocation_entry_including_singletons(&self) { todo!("translate CallExpression at Kotlin line 93") }

    pub fn failed_field_batches_record_once_before_tenant_code_throws(&self) { todo!("translate CallExpression at Kotlin line 111") }

    pub fn node_dispatch_records_each_partition_of_unique_i_ds_including_failed_singleton(&self) { todo!("translate CallExpression at Kotlin line 128") }

    pub fn context_construction_failure_counts_as_a_dispatch_but_not_a_resolver_invocation(&self) { todo!("translate CallExpression at Kotlin line 149") }

    pub fn node_resolver_construction_failure_counts_as_a_dispatch_without_an_invocation(&self) { todo!("translate CallExpression at Kotlin line 163") }

    pub fn unbatched_field_invocations_do_not_record_batch_sizes(&self) { todo!("translate CallExpression at Kotlin line 182") }

    pub fn failed_unbatched_node_invocations_do_not_record_batch_sizes(&self) { todo!("translate CallExpression at Kotlin line 197") }

// REVIEW excluded engine selector:     pub fn both_engines_report_field_and_node_batches_on_success_and_failure(&self, engine2: bool, fail: bool) { todo!("translate CallExpression at Kotlin line 216") }

// REVIEW excluded engine selector:     fn engine(&self, engine2: bool, field_resolver: BaseBatchedFieldResolver, node_resolver: BaseBatchedNodeResolver) -> Engine {
        let instrumentation = self.instrumentation_context.instrumentation;
        let registry = DispatcherRegistry::Impl::new(map_of(todo!("translate BinaryExpression at Kotlin line 255"), todo!("translate BinaryExpression at Kotlin line 256"), todo!("translate BinaryExpression at Kotlin line 257"), todo!("translate BinaryExpression at Kotlin line 258")), map_of(todo!("translate BinaryExpression at Kotlin line 265")), HashMap::new(), HashMap::new());
        let flags = todo!("translate ObjectLiteralExpression at Kotlin line 273");
        return EngineFactory::new(FullSchema::new(self.execution_schema), EngineConfiguration::default::copy(flags, instrumentation), registry)::create(self.execution_schema);
    }

    fn dispatch_sizes(&self, name: String, kind: String) -> Inferred { self.dispatches.todo!("translate CallExpression at Kotlin line 286").todo!("translate CallExpression at Kotlin line 288") }

    fn batch_sizes(&self, name: String, kind: String) -> Inferred { self.batches.todo!("translate CallExpression at Kotlin line 293").todo!("translate CallExpression at Kotlin line 295") }

    fn field_executor(&self, resolver: BaseBatchedFieldResolver) -> Inferred { FieldBatchResolverExecutorImpl::new(None, None, false, todo!("translate CallExpression at Kotlin line 297"), "Query.batch".to_owned(), self.field_factory, "Query.batch".to_owned()) }

    fn unbatched_field_executor(&self, resolver: BaseUnbatchedFieldResolver) -> Inferred { FieldUnbatchedResolverExecutorImpl::new(None, None, false, todo!("translate CallExpression at Kotlin line 300"), "Query.single".to_owned(), self.field_factory, "Query.single".to_owned()) }

    fn unbatched_node_executor(&self, resolver: BaseUnbatchedNodeResolver) -> Inferred { NodeUnbatchedResolverExecutorImpl::new(todo!("translate CallExpression at Kotlin line 302"), "TestNode".to_owned(), self.node_factory, "TestNode".to_owned(), false) }

    fn field_selector(&self) -> Inferred { FieldResolverExecutor::Selector::new(HashMap::new(), None, todo!("translate LambdaExpression at Kotlin line 304"), todo!("translate LambdaExpression at Kotlin line 304")) }

    fn node_selector(&self, id: String, selections: String) -> Inferred { NodeResolverExecutor::Selector::new(GlobalIDCodecDefault::serialize("TestNode".to_owned(), id), self.context.engine_selection_set_factory.engine_selection_set("TestNode".to_owned(), selections, HashMap::new())) }
}
