// Draft only. Source core/tenant/runtime/src/test/kotlin/viaduct/tenant/runtime/context/ConnectionFieldExecutionContextImplTest.kt
use std::collections::{HashMap, HashSet};
use vd_tenant_api::tests::execution_context_mocks::MockInternalContext;
use vd_tenant_api::tests::mocks::MockReflectionLoader;
use vd_tenant_api::selection_set::SelectionSet;
use vd_tenant_api::composite_output::CompositeOutput;
use vd_tenant_api::connection::Connection;
use vd_tenant_api::connection_arguments::ConnectionArguments;
use vd_tenant_api::object::Object;
use vd_tenant_api::offset_limit::OffsetLimit;
use vd_tenant_api::query::Query;
use vd_engine_api::engine_object_data::EngineObjectData;
use vd_shared_errors::exceptions::FrameworkException;
use vd_service_api::global_id_codec::GlobalIDCodec;
use vd_service_api::global_id_codec_default::GlobalIDCodecDefault;
use crate::tests::execution_context_test_schema::ExecutionContextTestSchema;

// Kotlin line 27
pub struct ConnectionFieldExecutionContextImplTest {

}

impl ConnectionFieldExecutionContextImplTest {
    pub fn new() -> Self {
        Self {  }
    }

    fn mk(&self, args: ConnectionArguments, global_id_codec: GlobalIDCodec, selection_set: SelectionSet<CompositeOutput>, sync_object_value_getter: Box<dyn Fn(Inferred) -> Option<Inferred>>) -> ConnectionFieldExecutionContextImpl<QueryType> { ConnectionFieldExecutionContextImpl::new(MockInternalContext::new(ExecutionContextTestSchema::schema, global_id_codec, MockReflectionLoader::new(Query::reflection)), create_mocking_wrapper(ExecutionContextTestSchema::schema), todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 48"), None, args, sync_object_value_getter, None, todo!("translate ClassLiteralExpression at Kotlin line 53"), todo!("translate ClassLiteralExpression at Kotlin line 54")) }

    pub fn arguments_is_correct(&self) { todo!("translate CallExpression at Kotlin line 59") }

    pub fn selections_is_correct(&self) { todo!("translate CallExpression at Kotlin line 66") }

    pub fn implements_internal_context(&self) {
        let ctx = mk();
        let internal_ctx = MockInternalContext::new(ExecutionContextTestSchema::schema, GlobalIDCodecDefault, MockReflectionLoader::new(Query::reflection));
        assert_eq!(internal_ctx.schema, ctx.schema);
    }

    pub fn missing_object_rss_data_is_a_framework_error(&self) { todo!("translate CallExpression at Kotlin line 84") }

    pub fn missing_query_rss_data_is_a_framework_error(&self) { todo!("translate CallExpression at Kotlin line 97") }

    pub fn object_rss_resolution_failures_are_wrapped_as_framework_errors(&self) { todo!("translate CallExpression at Kotlin line 110") }
}

pub struct ConnectionFieldExecutionContextImplTest_ConnArgs {

}

impl ConnectionFieldExecutionContextImplTest_ConnArgs {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn to_offset_limit(&self, default_page_size: i32) -> Inferred { OffsetLimit::new(0, default_page_size) }

    pub fn validate(&self) {

    }
}
