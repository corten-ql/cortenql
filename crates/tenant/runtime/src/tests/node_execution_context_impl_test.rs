// Draft only. Source core/tenant/runtime/src/test/kotlin/viaduct/tenant/runtime/context/NodeExecutionContextImplTest.kt
use std::collections::{HashMap, HashSet};
use vd_tenant_api::global_id::GlobalID;
use vd_tenant_api::tests::execution_context_mocks::MockInternalContext;
use vd_tenant_api::tests::mocks::MockReflectionLoader;
use vd_tenant_api::selection_set::SelectionSet;
use vd_tenant_api::node_object::NodeObject;
use vd_service_api::global_id_codec_default::GlobalIDCodecDefault;
use crate::tests::global_id_test_schema::GlobalIdTestSchema;

// Kotlin line 18
pub struct NodeExecutionContextImplTest {
    query_object: Inferred,
    user_id: GlobalID<NodeObject>,
}

impl NodeExecutionContextImplTest {
    pub fn new() -> Self {
        Self { query_object: mockk(), user_id: todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 24") }
    }

    fn mk(&self, user_id: GlobalID<NodeObject>, selection_set: SelectionSet<NodeObject>) -> NodeExecutionContextImpl {
        let wrapper = create_mocking_wrapper(GlobalIdTestSchema::schema, self.query_object);
        return NodeExecutionContextImpl::new(MockInternalContext::new(GlobalIdTestSchema::schema, GlobalIDCodecDefault, MockReflectionLoader::new(Query::reflection, User::reflection)), wrapper, selection_set, None, user_id);
    }

    pub fn properties(&self) {
        let ctx = mk();
        assert_eq!(self.user_id, ctx.id);
    }

    pub fn query(&self) { todo!("translate CallExpression at Kotlin line 56") }

    pub fn ref_(&self) {
        let ctx = mk();
        ctx.ref_(self.user_id);
    }
}
