// Draft only. Source core/tenant/runtime/src/test/kotlin/viaduct/tenant/runtime/execution/BatchResolverExecutorTest.kt
use std::collections::{HashMap, HashSet};
use vd_tenant_api::field_value::FieldValue;
use vd_tenant_api::base_field_execution_context::BaseFieldExecutionContext;
use vd_tenant_api::node_execution_context::NodeExecutionContext;
use vd_tenant_api::base_resolvers::BaseBatchedFieldResolver;
use vd_tenant_api::base_resolvers::BaseBatchedNodeResolver;
use vd_tenant_api::object_base::ObjectBase;
use vd_tenant_api::node_object::NodeObject;
use vd_engine_api::engine_execution_context::EngineExecutionContext;
use vd_engine_api::engine_object::EngineObject;
use vd_engine_api::engine_object_data::EngineObjectData;
use vd_engine_api::engine_selection_set::EngineSelectionSet;
use vd_engine_api::node_reference::NodeReference;
use vd_engine_api::field_resolver_executor::FieldResolverExecutor;
use vd_engine_api::node_resolver_executor::NodeResolverExecutor;
use vd_engine_runtime::tests::context_mocks::ContextMocks;
use vd_engine_runtime::data_loader_extensions::with_invocation_contexts;
use vd_shared_errors::exceptions::FrameworkException;
use vd_shared_errors::exceptions::TenantResolverException;
use vd_shared_errors::exceptions::TenantUsageException;
use vd_service_api::global_id_codec_default::GlobalIDCodecDefault;
use crate::resolver_execution_context_factory::FieldExecutionContextFactory;
use crate::resolver_execution_context_factory::NodeExecutionContextFactory;

// Kotlin line 43
pub struct BatchResolverExecutorTest {

}

impl BatchResolverExecutorTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn field_batch_executor_throws_framework_exception_for_non_list_batch_resolve_result(&self) {
        let resolver = NonListFieldBatchResolver::new();
        let resolver_context_factory = mockk();
        todo!("translate BinaryExpression at Kotlin line 68");
        let executor = FieldBatchResolverExecutorImpl::new(None, None, false, todo!("translate CallExpression at Kotlin line 76"), "Query.testField".to_owned(), resolver_context_factory, "Query.testField".to_owned());
        let exception = todo!("translate CallExpression at Kotlin line 82");
        assert_eq!("Unexpected return value from batchResolve function for field Query.testField: not a list".to_owned(), exception.message);
    }

    pub fn node_batch_executor_binds_results_by_context_independent_of_map_order(&self) {
        let contexts = vec![mockk(), mockk()];
        let resolver = ConfigurableNodeBatchResolver::new()::todo!("translate CallExpression at Kotlin line 100");
        let selectors = vec![create_node_selector("1".to_owned()), create_node_selector("2".to_owned())];
        let result = todo!("translate CallExpression at Kotlin line 110");
        assert_eq!("first".to_owned(), deepest_message(result.get_value(selectors[0])));
        assert_eq!("second".to_owned(), deepest_message(result.get_value(selectors[1])));
    }

    pub fn node_batch_executor_rejects_omitted_context_key(&self) {
        let context = mockk();
        let resolver = ConfigurableNodeBatchResolver::new();
        let selector = create_node_selector("missing".to_owned());
        let result = todo!("translate CallExpression at Kotlin line 124");
        assert!(todo!("translate IsExpression at Kotlin line 128"));
    }

    pub fn node_batch_executor_rejects_foreign_context_key(&self) {
        let input_context = mockk();
        let foreign_context = mockk();
        let resolver = ConfigurableNodeBatchResolver::new()::todo!("translate CallExpression at Kotlin line 135");
        let selector = create_node_selector("1".to_owned());
        let result = todo!("translate CallExpression at Kotlin line 142");
        assert!(todo!("translate IsExpression at Kotlin line 147"));
    }

    pub fn node_batch_executor_runs_duplicate_internal_id_groups_concurrently(&self) {
        let contexts = vec![mockk(), mockk()];
        let all_invocations_started = CompletableDeferred::new();
        let resolver = ConfigurableNodeBatchResolver::new()::todo!("translate CallExpression at Kotlin line 154");
        let selectors = vec![create_node_selector("same".to_owned()), create_node_selector("same".to_owned())];
        let result = todo!("translate CallExpression at Kotlin line 169");
        assert_eq!(vec![1, 1], resolver.invocations.todo!("translate CallExpression at Kotlin line 173"));
        assert_eq!(2, result.len());
    }

    pub fn node_batch_executor_rejects_context_returned_from_another_split_invocation(&self) {
        let contexts = vec![mockk(), mockk()];
        let resolver = ConfigurableNodeBatchResolver::new()::todo!("translate CallExpression at Kotlin line 180");
        let selectors = vec![create_node_selector("same".to_owned()), create_node_selector("same".to_owned())];
        let result = todo!("translate CallExpression at Kotlin line 189");
        assert!(result.values.todo!("translate CallExpression at Kotlin line 193"));
    }

    pub fn node_batch_executor_isolates_a_failing_split_invocation(&self) {
        let contexts = vec![mockk(), mockk()];
        let resolver = ConfigurableNodeBatchResolver::new()::todo!("translate CallExpression at Kotlin line 199");
        let selectors = vec![create_node_selector("same".to_owned()), create_node_selector("same".to_owned())];
        let result = todo!("translate CallExpression at Kotlin line 209");
        assert_eq!("expected".to_owned(), deepest_message(result.get_value(selectors.first())));
        assert_eq!("second invocation failed".to_owned(), deepest_message(result.get_value(selectors.last())));
    }

    pub fn node_batch_executor_builds_each_tenant_context_from_its_selector_invocation_context(&self) {
        let first_selector = create_node_selector("1".to_owned());
        let second_selector = create_node_selector("2".to_owned());
        let first_context = create_execution_context();
        let second_context = create_execution_context();
        let batch_context = create_execution_context().with_invocation_contexts(map_of(todo!("translate BinaryExpression at Kotlin line 226"), todo!("translate BinaryExpression at Kotlin line 227")));
        let captured_contexts = vec![];
        let resolver_context_factory = mockk();
        todo!("translate BinaryExpression at Kotlin line 232");
        let resolver = ConfigurableNodeBatchResolver::new()::todo!("translate CallExpression at Kotlin line 235");
        let executor = NodeBatchResolverExecutorImpl::new(todo!("translate CallExpression at Kotlin line 241"), "TestNode".to_owned(), resolver_context_factory, "TestNode".to_owned(), false);
        todo!("translate CallExpression at Kotlin line 248");
        assert_eq!(vec![first_context, second_context], captured_contexts);
    }

    pub fn node_batch_executor_keeps_success_and_error_values_on_their_selectors(&self) {
        let contexts = vec![mockk(), mockk()];
        let data = mockk();
        let failure = IllegalStateException::new("second failed".to_owned());
        let resolver = ConfigurableNodeBatchResolver::new()::todo!("translate CallExpression at Kotlin line 260");
        let selectors = vec![create_node_selector("1".to_owned()), create_node_selector("2".to_owned())];
        let result = todo!("translate CallExpression at Kotlin line 270");
        assert_same(data, result.get_value(selectors[0]).get_or_throw());
        let error = assert_instance_of(todo!("translate ClassLiteralExpression at Kotlin line 275").java, result.get_value(selectors[1]).exception_or_null());
        assert_same(failure, error.cause);
    }

    pub fn node_batch_executor_attributes_null_invalid_and_unresolved_reference_results(&self) {
        let contexts = todo!("translate CallExpression at Kotlin line 281");
        let resolver = ConfigurableNodeBatchResolver::new()::todo!("translate CallExpression at Kotlin line 282");
        let selectors = vec![create_node_selector("1".to_owned()), create_node_selector("2".to_owned()), create_node_selector("3".to_owned())];
        let result = todo!("translate CallExpression at Kotlin line 293");
        selectors.todo!("translate CallExpression at Kotlin line 297");
    }

    pub fn node_batch_executor_attributes_independent_resolver_cancellation(&self) {
        let cancellation = CancellationException::new("resolver cancelled".to_owned());
        let resolver = ConfigurableNodeBatchResolver::new()::todo!("translate CallExpression at Kotlin line 306");
        let selector = create_node_selector("1".to_owned());
        let result = todo!("translate CallExpression at Kotlin line 311");
        let error = assert_instance_of(todo!("translate ClassLiteralExpression at Kotlin line 315").java, result.get_value(selector).exception_or_null());
        assert_same(cancellation, error.cause);
    }

    pub fn request_cancellation_stops_a_pending_node_batch_invocation(&self) { todo!("translate CallExpression at Kotlin line 321") }

    fn create_field_selector(&self) -> Selector { FieldResolverExecutor::Selector::new(HashMap::new(), None, todo!("translate LambdaExpression at Kotlin line 350"), todo!("translate LambdaExpression at Kotlin line 351")) }

    fn create_node_selector(&self, internal_id: String) -> Selector { NodeResolverExecutor::Selector::new(GlobalIDCodecDefault::serialize("TestNode".to_owned(), internal_id), mockk()) }

    fn create_node_executor(&self, resolver: ConfigurableNodeBatchResolver, contexts: Vec<NodeExecutionContext<KotlinAny>>) -> NodeBatchResolverExecutorImpl {
        let resolver_context_factory = mockk();
        todo!("translate BinaryExpression at Kotlin line 365");
        return NodeBatchResolverExecutorImpl::new(todo!("translate CallExpression at Kotlin line 369"), "TestNode".to_owned(), resolver_context_factory, "TestNode".to_owned(), true);
    }

    fn deepest_message(&self, result: Result<KotlinAny>) -> Option<String> { todo!("translate CallExpression at Kotlin line 377").last().message }

    fn create_execution_context(&self) -> EngineExecutionContext { ContextMocks::new()::engine_execution_context }
}

pub struct BatchResolverExecutorTest_TestNodeGRT {
    pub data: EngineObject,
}

impl BatchResolverExecutorTest_TestNodeGRT {
    pub fn new(data: EngineObject) -> Self {
        Self { data }
    }
}

pub struct BatchResolverExecutorTest_NonListFieldBatchResolver {

}

impl BatchResolverExecutorTest_NonListFieldBatchResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn invoke_field_batch_resolver(&self, contexts: Vec<BaseFieldExecutionContext<KotlinAny, KotlinAny, KotlinAny>>) -> KotlinAny { "not a list".to_owned() }
}

pub struct BatchResolverExecutorTest_ConfigurableNodeBatchResolver {
    pub invocations: Inferred,
    pub result_factory: Box<dyn Fn(Vec<NodeExecutionContext<KotlinAny>>) -> HashMap<NodeExecutionContext<KotlinAny>, FieldValue<KotlinAny>>>,
}

impl BatchResolverExecutorTest_ConfigurableNodeBatchResolver {
    pub fn new() -> Self {
        Self { invocations: vec![], result_factory: todo!("translate LambdaExpression at Kotlin line 56") }
    }

    pub async fn invoke_node_batch_resolver(&self, contexts: Vec<NodeExecutionContext<KotlinAny>>) -> HashMap<NodeExecutionContext<KotlinAny>, FieldValue<KotlinAny>> {
        self.invocations.add(contexts);
        return result_factory(contexts);
    }
}
