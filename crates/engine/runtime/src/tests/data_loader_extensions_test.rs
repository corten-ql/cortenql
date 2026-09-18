// Draft only. Source core/engine/runtime/src/test/kotlin/viaduct/engine/runtime/DataLoaderExtensionsTest.kt
use std::collections::{HashMap, HashSet};
use vd_shared_dataloader::internal_data_loader::BatchLoaderEnvironment;
use vd_shared_dataloader::data_loader::DataLoader;
use vd_shared_dataloader::internal_data_loader::DispatchingContext;
use vd_engine_api::caller::Caller;
use vd_engine_api::engine_execution_context::EngineExecutionContext;
use vd_engine_api::resolver_instrumentation_context::ResolverInstrumentationContext;
use vd_engine_api::batch_execution_context::invocation_context_for;
use vd_engine_api::tests::mocks::MockFieldBatchResolverExecutor;
use vd_engine_api::tests::mocks::MockNodeBatchResolverExecutor;
use crate::instrumented_engine_execution_context::InstrumentedEngineExecutionContext;
use crate::tests::context_mocks::ContextMocks;

// Kotlin line 25
pub struct DataLoaderExtensionsTest {
    loader: Inferred,
}

impl DataLoaderExtensionsTest {
    pub fn new() -> Self {
        Self { loader: mockk() }
    }

    pub fn combined_batches_retain_the_first_input_s_instrumentation_context(&self) {
        let first_instrumentation = ResolverInstrumentationContext::new(mockk(), mockk());
        let second_instrumentation = ResolverInstrumentationContext::new(mockk(), mockk());
        let first = ResolverInvocationContext::new(context(), first_instrumentation);
        let second = ResolverInvocationContext::new(context(), second_instrumentation);
        let batch = self.loader.invocation_context_for_batch_load_from_keys(set_of("a".to_owned(), "b".to_owned()), environment(map_of(todo!("translate BinaryExpression at Kotlin line 35"), todo!("translate BinaryExpression at Kotlin line 35"))));
        assert_same(first_instrumentation, batch.instrumentation_context);
        assert_same(first.execution_context, batch.execution_context.invocation_context_for("a".to_owned()));
        assert_same(second.execution_context, batch.execution_context.invocation_context_for("b".to_owned()));
    }

    fn context(&self) -> EngineExecutionContext { ContextMocks::new()::engine_execution_context }

    fn environment(&self, key_contexts: HashMap<String, Option<KotlinAny>>) -> Inferred { BatchLoaderEnvironment::new(key_contexts.todo!("translate CallExpression at Kotlin line 49"), key_contexts.len(), todo!("translate ObjectLiteralExpression at Kotlin line 53")) }

    pub fn with_invocation_contexts_exposes_the_context_captured_for_each_selector(&self) {
        let first = context().copy(Caller::new("tenant".to_owned(), "Query".to_owned(), "field".to_owned()));
        let second = context();
        let batch = first.with_invocation_contexts(map_of(todo!("translate BinaryExpression at Kotlin line 61"), todo!("translate BinaryExpression at Kotlin line 61")));
        assert_null(batch.as_impl().current_resolver);
        assert_same(first, batch.invocation_context_for("a".to_owned()));
        assert_same(second, batch.invocation_context_for("b".to_owned()));
    }

    pub fn invocation_context_for_fails_when_the_selector_was_never_captured(&self) {
        let batch = context().with_invocation_contexts(map_of(todo!("translate BinaryExpression at Kotlin line 70")));
        let error = todo!("translate CallExpression at Kotlin line 72");
        assert!(todo!("translate PostfixExpression at Kotlin line 74").contains("No invocation context was captured for selector missing".to_owned()));
    }

    pub fn invocation_context_for_batch_load_from_keys_returns_the_sole_context_for_a_single_key(&self) {
        let handle = mockk();
        let only = ContextMocks::new()::invocation_context(EngineExecutionContextImpl::FieldExecutionScopeImpl::new(), None, handle);
        let result = self.loader.invocation_context_for_batch_load_from_keys(set_of("a".to_owned()), environment(map_of(todo!("translate BinaryExpression at Kotlin line 82"))));
        assert_same(only, result.execution_context);
        assert_same(handle, result.execution_context.execution_handle);
    }

    pub fn invocation_context_for_batch_load_from_keys_fails_when_there_are_no_keys(&self) {
        let error = todo!("translate CallExpression at Kotlin line 90");
        assert!(todo!("translate PostfixExpression at Kotlin line 94").contains("No resolver invocation context provided to internalLoad".to_owned()));
    }

    pub fn invocation_context_for_batch_load_from_keys_fails_when_the_first_key_carries_a_foreign_context(&self) {
        let error = todo!("translate CallExpression at Kotlin line 99");
        assert!(todo!("translate PostfixExpression at Kotlin line 103").contains("No resolver invocation context provided to internalLoad".to_owned()));
    }

    pub fn invocation_context_for_batch_load_from_keys_fails_when_a_batched_key_has_no_context(&self) {
        let error = todo!("translate CallExpression at Kotlin line 108");
        assert!(todo!("translate PostfixExpression at Kotlin line 115").contains("No resolver invocation context provided for selector b".to_owned()));
    }

    pub fn combined_batches_clear_field_state_and_retain_request_state(&self, instrumented: bool) {
        let scoped = ContextMocks::new(Any::new())::engine_execution_context::copy(todo!("translate LambdaExpression at Kotlin line 122"), mockk(), Caller::new("tenant".to_owned(), "Query".to_owned(), "field".to_owned()));
        let first = if instrumented { InstrumentedEngineExecutionContext::new(scoped, mockk(), mockk()) } else { scoped };
        let other = context();
        let result = self.loader.invocation_context_for_batch_load_from_keys(set_of("a".to_owned(), "b".to_owned()), environment(map_of(todo!("translate BinaryExpression at Kotlin line 136"), todo!("translate BinaryExpression at Kotlin line 136"))));
        let batch = result.execution_context;
        assert!(batch.field_scope.fragments.is_empty());
        assert!(batch.field_scope.variables.is_empty());
        assert_null(batch.as_impl().current_resolver);
        assert_null(batch.as_impl().data_fetching_environment);
        assert_same(scoped.full_schema, batch.full_schema);
        assert_same(scoped.request_context, batch.request_context);
        assert_same(scoped.engine, batch.engine);
        let field_resolver = MockFieldBatchResolverExecutor::new("Query.field".to_owned());
        let node_resolver = MockNodeBatchResolverExecutor::new("User".to_owned());
        let dispatchers = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 149");
        assert_same(scoped.field_data_loader(field_resolver), dispatchers.field_data_loader(field_resolver));
        assert_same(scoped.node_data_loader(node_resolver), dispatchers.node_data_loader(node_resolver));
        assert_same(first, batch.invocation_context_for("a".to_owned()));
        assert_same(other, batch.invocation_context_for("b".to_owned()));
    }
}
