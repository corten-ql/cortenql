// Draft only. Source core/tenant/runtime/src/test/kotlin/viaduct/tenant/runtime/execution/UnbatchedResolverInterruptionTest.kt
use std::collections::{HashMap, HashSet};
use vd_tenant_api::base_field_execution_context::BaseFieldExecutionContext;
use vd_tenant_api::node_execution_context::NodeExecutionContext;
use vd_tenant_api::base_resolvers::BaseUnbatchedFieldResolver;
use vd_tenant_api::base_resolvers::BaseUnbatchedNodeResolver;
use vd_engine_api::tests::mocks::MockSchema;
use vd_engine_api::field_resolver_executor::FieldResolverExecutor;
use vd_engine_api::node_resolver_executor::NodeResolverExecutor;
use vd_engine_runtime::tests::context_mocks::ContextMocks;
use vd_service_api::global_id_codec_default::GlobalIDCodecDefault;
use crate::resolver_execution_context_factory::FieldExecutionContextFactory;
use crate::resolver_execution_context_factory::NodeExecutionContextFactory;

// Kotlin line 22
pub struct UnbatchedResolverInterruptionTest {
    schema: Inferred,
    context: Inferred,
}

impl UnbatchedResolverInterruptionTest {
    pub fn new() -> Self {
        Self { schema: MockSchema::mk("type TestNode { id: ID }".to_owned()), context: ContextMocks::new(self.schema)::engine_execution_context }
    }

    pub fn unbatched_executors_propagate_tenant_interruption_instead_of_returning_it(&self) { todo!("translate CallExpression at Kotlin line 28") }

    fn field_executor_throwing(&self, failure: KotlinError) -> FieldUnbatchedResolverExecutorImpl {
        let resolver = todo!("translate ObjectLiteralExpression at Kotlin line 36");
        let factory = todo!("translate CallExpression at Kotlin line 39");
        return FieldUnbatchedResolverExecutorImpl::new(None, None, false, todo!("translate CallExpression at Kotlin line 40"), "Query.single".to_owned(), factory, "Query.single".to_owned());
    }

    fn node_executor_throwing(&self, failure: KotlinError) -> NodeUnbatchedResolverExecutorImpl {
        let resolver = todo!("translate ObjectLiteralExpression at Kotlin line 44");
        let factory = todo!("translate CallExpression at Kotlin line 47");
        return NodeUnbatchedResolverExecutorImpl::new(todo!("translate CallExpression at Kotlin line 48"), "TestNode".to_owned(), factory, "TestNode".to_owned(), false);
    }

    fn field_selector(&self) -> Inferred { FieldResolverExecutor::Selector::new(HashMap::new(), None, todo!("translate LambdaExpression at Kotlin line 51"), todo!("translate LambdaExpression at Kotlin line 51")) }

    fn node_selector(&self) -> Inferred { NodeResolverExecutor::Selector::new(GlobalIDCodecDefault::serialize("TestNode".to_owned(), "a".to_owned()), self.context.engine_selection_set_factory.engine_selection_set("TestNode".to_owned(), "id".to_owned(), HashMap::new())) }
}
