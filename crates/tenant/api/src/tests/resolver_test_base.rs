// Draft only. Source core/tenant/api/src/testFixtures/kotlin/viaduct/api/testing/ResolverTestBase.kt
use std::collections::{HashMap, HashSet};
use crate::connection_resolver_base::ConnectionResolverBase;
use crate::field_resolver_base::FieldResolverBase;
use crate::field_value::FieldValue;
use crate::mutation_resolver_base::MutationResolverBase;
use crate::node_resolver_base::NodeResolverBase;
use crate::execution_context::ExecutionContext;
use crate::node_execution_context::NodeExecutionContext;
use crate::variables_provider_context::VariablesProviderContext;
use crate::global_id::GlobalID;
use crate::base_resolvers::BaseBatchedFieldResolver;
use crate::base_resolvers::BaseBatchedNodeResolver;
use crate::base_resolvers::BaseUnbatchedFieldResolver;
use crate::base_resolvers::BaseUnbatchedNodeResolver;
use crate::internal_context::InternalContext;
use crate::object_base::ObjectBase;
use crate::object_base_test_helpers::ObjectBaseTestHelpers;
use crate::internal_context::internal;
use crate::selection_set_factory::SelectionSetFactory;
use crate::tests::execution_context_mocks::MockExecutionContext;
use crate::tests::execution_context_mocks::MockInternalContext;
use crate::tests::execution_context_mocks::PrebakedResults;
use crate::tests::mocks::mock_reflection_loader;
use crate::type_::Type;
use crate::tests::field_batch_resolver_spec::FieldBatchResolverSpec;
use crate::tests::field_resolver_spec::FieldResolverSpec;
use crate::tests::mutation_resolver_spec::MutationResolverSpec;
use crate::tests::node_batch_resolver_spec::NodeBatchResolverSpec;
use crate::tests::node_resolver_spec::NodeResolverSpec;
use crate::tests::base_resolver_spec::BaseResolverSpec;
use crate::tests::base_resolver_spec::build_context_mutation_map;
use crate::tests::base_resolver_spec::build_context_query_map;
use crate::arguments::Arguments;
use crate::mutation::Mutation;
use crate::node_object::NodeObject;
use crate::object::Object;
use crate::query::Query;
use vd_shared_apiannotations::experimental_api::ExperimentalApi;
use vd_shared_apiannotations::internal_api::InternalApi;
use vd_shared_apiannotations::visible_for_test::VisibleForTest;
use vd_engine_wiring::schema_factory::SchemaFactory;
use vd_engine_api::engine_schema::EngineSchema;
use vd_engine_runtime::default_coroutine_interop::DefaultCoroutineInterop;
use vd_engine_runtime::engine_selection_set_factory_impl::EngineSelectionSetFactoryImpl;
use vd_service_api::global_id_codec_default::GlobalIDCodecDefault;
use vd_tenant_runtime::selection_set_factory_impl::SelectionSetFactoryImpl;

// Kotlin line 51
pub struct ResolverTestBase {
    pub context: ExecutionContext,
    selection_set_factory: SelectionSetFactory,
}

impl ResolverTestBase {
    pub fn new() -> Self {
        Self { context: todo!("derive property at Kotlin line 82"), selection_set_factory: todo!("derive property at Kotlin line 99") }
    }

    fn get_schema(&self) -> EngineSchema { SchemaFactory::new(DefaultCoroutineInterop)::from_resources() }

    pub async fn run_field_resolver<O, Q, A, R>(&self, resolver: FieldResolverBase<O, Q, A, R>, block: Inferred) -> R {
        let inputs = FieldResolverSpec::new()::apply(block);
        let ctx = inputs.create_context(todo!("translate ClassLiteralExpression at Kotlin line 113").java, self.context.internal, self.selection_set_factory);
        todo!("translate AnnotatedExpression at Kotlin line 114");
    }

    pub async fn run_mutation_field_resolver<Q, M, A, R>(&self, resolver: MutationResolverBase<Q, M, A, R>, block: Inferred) -> R {
        let inputs = MutationResolverSpec::new()::apply(block);
        let ctx = inputs.create_context(todo!("translate ClassLiteralExpression at Kotlin line 127").java, self.context.internal, self.selection_set_factory);
        todo!("translate AnnotatedExpression at Kotlin line 128");
    }

    pub async fn run_field_batch_resolver<O, Q, A, R>(&self, resolver: FieldResolverBase<O, Q, A, R>, block: Inferred) -> Vec<FieldValue<R>> {
        let inputs = FieldBatchResolverSpec::new()::apply(block);
        let contexts = inputs.create_contexts(todo!("translate ClassLiteralExpression at Kotlin line 141").java, self.context.internal, self.selection_set_factory);
        todo!("translate AnnotatedExpression at Kotlin line 142");
    }

    pub async fn run_node_resolver<T>(&self, resolver: NodeResolverBase<T>, block: Inferred) -> T {
        let inputs = NodeResolverSpec::new()::apply(block);
        let ctx = inputs.create_context(todo!("translate ClassLiteralExpression at Kotlin line 156").java, self.context.internal, self.selection_set_factory);
        todo!("translate AnnotatedExpression at Kotlin line 157");
    }

    pub async fn run_node_batch_resolver<T>(&self, resolver: NodeResolverBase<T>, block: Inferred) -> HashMap<NodeExecutionContext<T>, FieldValue<T>> {
        let inputs = NodeBatchResolverSpec::new()::apply(block);
        let contexts = inputs.create_contexts(todo!("translate ClassLiteralExpression at Kotlin line 170").java, self.context.internal, self.selection_set_factory);
        todo!("translate AnnotatedExpression at Kotlin line 171");
    }

    pub fn global_id_for<T>(&self, type_: Type<T>, internal_id: String) -> GlobalID<T> { self.context.global_id_for(type_, internal_id) }

    pub fn build_context_query_map(&self, context_queries: Vec<Query>) -> PrebakedResults<Query> { build_context_query_map(context_queries, self.context.internal, self.selection_set_factory) }

    pub fn build_context_mutation_map(&self, context_mutations: Vec<Mutation>) -> PrebakedResults<Mutation> { build_context_mutation_map(context_mutations, self.context.internal, self.selection_set_factory) }

    pub fn create_variables_provider_context<T>(&self, arguments: T) -> VariablesProviderContext<T> { todo!("translate ObjectLiteralExpression at Kotlin line 185") }

    pub fn mk_selection_set_factory(&self) -> SelectionSetFactory { SelectionSetFactoryImpl::new(EngineSelectionSetFactoryImpl::new(get_schema()), GlobalIDCodecDefault) }

    pub fn put<R, T>(&self, name: String, value: Option<KotlinAny>, alias: String) -> T { ObjectBaseTestHelpers::put_with_alias(self, name, value, alias) }
}
