// Draft only. Source core/tenant/runtime/src/test/kotlin/viaduct/tenant/runtime/context/MutationFieldExecutionContextImplTest.kt
use std::collections::{HashMap, HashSet};
use vd_tenant_api::graph_ql_operation::GraphQLOperation;
use vd_tenant_api::mutation_from_annotation::MutationFromAnnotation;
use vd_tenant_api::tests::execution_context_mocks::MockInternalContext;
use vd_tenant_api::tests::mocks::MockReflectionLoader;
use vd_tenant_api::selection_set::SelectionSet;
use vd_tenant_api::query::Query;
use vd_service_api::global_id_codec_default::GlobalIDCodecDefault;
use crate::tests::execution_context_test_schema::ExecutionContextTestSchema;

// Kotlin line 21
pub struct TypenameMutation {

}

impl TypenameMutation {
    pub fn new() -> Self {
        Self {  }
    }
}

// Kotlin line 24
pub struct MutationFieldExecutionContextImplTest {
    mutation_object: Inferred,
}

impl MutationFieldExecutionContextImplTest {
    pub fn new() -> Self {
        Self { mutation_object: mockk() }
    }

    fn mk(&self) -> MutationFieldExecutionContextImpl<QueryType, Mutation> {
        let wrapper = create_mocking_wrapper(ExecutionContextTestSchema::schema, self.mutation_object);
        return MutationFieldExecutionContextImpl::new(MockInternalContext::new(ExecutionContextTestSchema::schema, GlobalIDCodecDefault, MockReflectionLoader::new(Query::reflection, Mutation::reflection)), wrapper, no_selections, None, Args);
    }

    pub fn mutation(&self) { todo!("translate CallExpression at Kotlin line 48") }

    pub fn delegation(&self) {
        let ctx = mk();
        assert_eq!(Args, ctx.arguments);
        assert_eq!(SelectionSet::no_selections, ctx.selections());
    }
}
