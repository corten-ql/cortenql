// Draft only. Source core/tenant/runtime/src/test/kotlin/viaduct/tenant/runtime/context/FieldExecutionContextImplTest.kt
use std::collections::{HashMap, HashSet};
use vd_tenant_api::base_field_execution_context::Caller;
use vd_tenant_api::tests::execution_context_mocks::MockInternalContext;
use vd_tenant_api::tests::mocks::MockReflectionLoader;
use vd_tenant_api::selection_set::SelectionSet;
use vd_tenant_api::arguments::Arguments;
use vd_tenant_api::composite_output::CompositeOutput;
use vd_tenant_api::object::Object;
use vd_tenant_api::query::Query;
use vd_engine_api::caller::Caller;
use vd_shared_errors::exceptions::FrameworkException;
use vd_service_api::global_id_codec::GlobalIDCodec;
use vd_service_api::global_id_codec_default::GlobalIDCodecDefault;
use crate::tests::execution_context_test_schema::ExecutionContextTestSchema;

// Kotlin line 27
pub struct FieldExecutionContextImplTest {
    query_object: Inferred,
}

impl FieldExecutionContextImplTest {
    pub fn new() -> Self {
        Self { query_object: mockk() }
    }

    fn mk(&self, args: Arguments, global_id_codec: GlobalIDCodec, selection_set: SelectionSet<CompositeOutput>, owned_selections: Lazy<SelectionSet<CompositeOutput>>, caller: Option<EngineCaller>) -> FieldExecutionContextImpl<QueryType> {
        let wrapper = create_mocking_wrapper(ExecutionContextTestSchema::schema, self.query_object, caller);
        return FieldExecutionContextImpl::new(MockInternalContext::new(ExecutionContextTestSchema::schema, global_id_codec, MockReflectionLoader::new(Query::reflection)), wrapper, selection_set, None, args, None, None, todo!("translate ClassLiteralExpression at Kotlin line 55"), todo!("translate ClassLiteralExpression at Kotlin line 56"), owned_selections);
    }

    pub fn properties(&self) { todo!("translate CallExpression at Kotlin line 63") }

    pub fn owned_selections_are_projected_only_on_first_access(&self) {
        let mut projection_count = 0;
        let projected = no_selections;
        let owned_selections = todo!("translate CallExpression at Kotlin line 73");
        let context = mk(owned_selections);
        context.selections();
        assert_eq!(0, projection_count);
        assert_eq!(projected, context.owned_selections());
        assert_eq!(projected, context.owned_selections());
        assert_eq!(1, projection_count);
    }

    pub fn caller_maps_engine_metadata_and_defaults_to_null(&self) {
        assert_eq!(None, mk().caller);
        let ctx = mk(EngineCaller::new("creator-tenant".to_owned(), "Whatever".to_owned(), "listing".to_owned()));
        assert_eq!(Caller::new("creator-tenant".to_owned(), "Whatever".to_owned(), "listing".to_owned()), ctx.caller);
        assert!(todo!("translate BinaryExpression at Kotlin line 103"));
    }

    pub fn query(&self) { todo!("translate CallExpression at Kotlin line 108") }

    pub fn missing_object_rss_data_is_a_framework_error(&self) { todo!("translate CallExpression at Kotlin line 116") }

    pub fn missing_query_rss_data_is_a_framework_error(&self) { todo!("translate CallExpression at Kotlin line 129") }
}
