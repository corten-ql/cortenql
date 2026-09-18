// Draft only. Source core/tenant/runtime/src/test/kotlin/viaduct/tenant/runtime/execution/FieldBatchResolverExecutorImplTest.kt
use std::collections::{HashMap, HashSet};
use vd_tenant_api::field_value::FieldValue;
use vd_tenant_api::base_field_execution_context::BaseFieldExecutionContext;
use vd_tenant_api::base_resolvers::BaseBatchedFieldResolver;
use vd_engine_api::engine_execution_context::EngineExecutionContext;
use vd_engine_api::tests::mocks::MockSchema;
use vd_engine_api::tests::mocks::create_engine_object_data;
use vd_engine_api::field_resolver_executor::FieldResolverExecutor;
use vd_engine_runtime::tests::context_mocks::ContextMocks;
use vd_engine_runtime::data_loader_extensions::with_invocation_contexts;
use vd_shared_errors::exceptions::FrameworkException;
use vd_shared_errors::exceptions::TenantResolverException;
use vd_shared_errors::exceptions::TenantUsageException;
use crate::resolver_execution_context_factory::FieldExecutionContextFactory;

// Kotlin line 29
pub struct FieldBatchResolverExecutorImplTest {
    object_data: Inferred,
    resolver_context: Inferred,
    resolver_context_factory: Inferred,
    engine_execution_context: Inferred,
}

impl FieldBatchResolverExecutorImplTest {
    pub fn new() -> Self {
        Self { object_data: create_engine_object_data(MockSchema::minimal::schema::query_type, HashMap::new()), resolver_context: mockk(), resolver_context_factory: todo!("translate CallExpression at Kotlin line 33"), engine_execution_context: ContextMocks::new()::engine_execution_context }
    }

    pub fn batch_resolve_throws_when_resolver_returns_non_list(&self) {
        let executor = create_executor(TestBatchResolver::new("not-a-list".to_owned()));
        let thrown = todo!("translate CallExpression at Kotlin line 44");
        assert!(todo!("translate PostfixExpression at Kotlin line 50").contains("Unexpected return value from batchResolve function".to_owned()));
    }

    pub fn batch_resolve_throws_when_resolver_returns_wrong_batch_size(&self) {
        let executor = create_executor(TestBatchResolver::new(vec![FieldValue::of_value("only-one".to_owned())]));
        let thrown = todo!("translate CallExpression at Kotlin line 57");
        let cause = thrown.cause.should_be_instance_of();
        assert!(todo!("translate PostfixExpression at Kotlin line 64").contains("was given a batch of size 2 but returned 1 elements".to_owned()));
        assert_eq!("Query.batchedField".to_owned(), thrown.resolver);
    }

    pub fn batch_resolve_returns_failure_when_batch_item_is_not_field_value(&self) {
        let selector = selector();
        let executor = create_executor(TestBatchResolver::new(vec!["wrong-shape".to_owned()]));
        let result = todo!("translate CallExpression at Kotlin line 74");
        let thrown = result.get_value(selector).exception_or_null().should_be_instance_of();
        let cause = thrown.cause.should_be_instance_of();
        assert!(todo!("translate PostfixExpression at Kotlin line 80").contains("Unexpected result type that is not a FieldValue".to_owned()));
        assert_eq!("Query.batchedField".to_owned(), thrown.resolver);
    }

    pub fn batch_resolve_preserves_framework_exception_from_error_field_value(&self) {
        let selector = selector();
        let framework_failure = FrameworkException::new("framework failure".to_owned());
        let executor = create_executor(TestBatchResolver::new(vec![FieldValue::of_error(framework_failure)]));
        let result = todo!("translate CallExpression at Kotlin line 91");
        assert_same(framework_failure, result.get_value(selector).exception_or_null());
    }

    pub fn batch_resolve_builds_each_tenant_context_from_its_selector_invocation_context(&self) {
        let first_selector = selector();
        let second_selector = selector();
        let first_context = todo!("translate CallExpression at Kotlin line 102");
        let second_context = todo!("translate CallExpression at Kotlin line 105");
        let batch_context = ContextMocks::new()::engine_execution_context::with_invocation_contexts(map_of(todo!("translate BinaryExpression at Kotlin line 111"), todo!("translate BinaryExpression at Kotlin line 112")));
        let captured_contexts = vec![];
        let factory = todo!("translate CallExpression at Kotlin line 116");
        let executor = FieldBatchResolverExecutorImpl::new(None, None, false, todo!("translate CallExpression at Kotlin line 125"), "Query.batchedField".to_owned(), factory, "Query.batchedField".to_owned());
        todo!("translate CallExpression at Kotlin line 131");
        assert_eq!(vec![first_context, second_context], captured_contexts);
    }

    fn create_executor(&self, resolver: TestBatchResolver) -> FieldBatchResolverExecutorImpl { FieldBatchResolverExecutorImpl::new(None, None, false, todo!("translate CallExpression at Kotlin line 143"), "Query.batchedField".to_owned(), self.resolver_context_factory, "Query.batchedField".to_owned()) }

    fn selector(&self) -> Selector { FieldResolverExecutor::Selector::new(HashMap::new(), None, todo!("translate LambdaExpression at Kotlin line 153"), todo!("translate LambdaExpression at Kotlin line 154")) }
}

pub struct FieldBatchResolverExecutorImplTest_TestBatchResolver {
    result: Option<KotlinAny>,
}

impl FieldBatchResolverExecutorImplTest_TestBatchResolver {
    pub fn new(result: Option<KotlinAny>) -> Self {
        Self { result }
    }

    pub async fn invoke_field_batch_resolver(&self, contexts: Vec<BaseFieldExecutionContext<KotlinAny, KotlinAny, KotlinAny>>) -> Option<KotlinAny> {
        return self.result;
    }
}
