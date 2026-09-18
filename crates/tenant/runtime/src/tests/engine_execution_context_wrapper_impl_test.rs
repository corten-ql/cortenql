// Draft only. Source core/tenant/runtime/src/test/kotlin/viaduct/tenant/runtime/context/EngineExecutionContextWrapperImplTest.kt
use std::collections::{HashMap, HashSet};
use vd_tenant_api::global_id::GlobalID;
use vd_tenant_api::input_like_base::InputLikeBase;
use vd_tenant_api::internal_context::InternalContext;
use vd_tenant_api::tests::mocks::MockType;
use vd_tenant_api::root_object_field::RootObjectField;
use vd_tenant_api::type_::Type;
use vd_tenant_api::arguments::Arguments;
use vd_tenant_api::mutation::Mutation;
use vd_tenant_api::object::Object;
use vd_tenant_api::query::Query;
use vd_shared_apiannotations::experimental_api::ExperimentalApi;
use vd_engine_api::engine_execution_context::EngineExecutionContext;
use vd_engine_api::engine_object_data::EngineObjectData;
use vd_engine_api::engine_schema::EngineSchema;
use vd_engine_api::engine_selection_set::EngineSelectionSet;
use vd_engine_api::resolve_selection_set_options::ResolveSelectionSetOptions;
use vd_engine_api::root_field_reference::RootFieldReference;
use vd_engine_api::tests::mocks::MockSchema;
use vd_engine_runtime::tests::context_mocks::ContextMocks;
use vd_shared_errors::exceptions::FrameworkException;
use vd_shared_errors::exceptions::TenantUsageException;
use crate::fake_grt::FakeMutation;
use crate::fake_grt::FakeObject;
use crate::fake_grt::FakeQuery;
use crate::selection_set_impl::SelectionSetImpl;

// Kotlin line 50
pub struct EngineExecutionContextWrapperImplTest {
    graphql_object_type: Inferred,
    foo_type: Inferred,
    query_type: Inferred,
    mutation_type: Inferred,
    field_no_args: Inferred,
}

impl EngineExecutionContextWrapperImplTest {
    pub fn new() -> Self {
        Self { graphql_object_type: GraphQLObjectType::new_object()::name("Foo".to_owned())::build(), foo_type: todo!("translate ObjectLiteralExpression at Kotlin line 53"), query_type: todo!("translate ObjectLiteralExpression at Kotlin line 58"), mutation_type: todo!("translate ObjectLiteralExpression at Kotlin line 63"), field_no_args: todo!("translate ObjectLiteralExpression at Kotlin line 69") }
    }

    fn mock_schema(&self) -> EngineSchema { todo!("translate CallExpression at Kotlin line 77") }

    fn mock_ctx(&self, schema: EngineSchema) -> InternalContext { todo!("translate CallExpression at Kotlin line 82") }

    fn mock_root_field_ref(&self) -> MockRootFieldRef { todo!("translate CallExpression at Kotlin line 87") }

    pub fn rejects_defer_in_named_fragments_referenced_by_a_query(&self) {
        let fragments = Parser::parse("fragment Outer on Query { ...Inner } fragment Inner on Query { ... on Query @defer { __typename } }".to_owned())::get_definitions_of_type(todo!("translate ClassLiteralExpression at Kotlin line 95").java)::todo!("translate CallExpression at Kotlin line 95");
        let wrapper = EngineExecutionContextWrapperImpl::new(ContextMocks::new()::engine_execution_context, fragments);
        let error = todo!("translate CallExpression at Kotlin line 98");
        assert!(todo!("translate PostfixExpression at Kotlin line 102").contains("@defer is not allowed in ctx.query or ctx.mutation operations.".to_owned()), error.message);
        assert!(todo!("translate PostfixExpression at Kotlin line 103").contains("Found: @defer in fragment 'Inner' at 1:".to_owned()), error.message);
    }

    pub fn rejects_defer_in_query_selections_even_when_the_selection_is_skipped(&self) {
        let wrapper = EngineExecutionContextWrapperImpl::new(ContextMocks::new()::engine_execution_context);
        todo!("translate CallExpression at Kotlin line 110");
    }

    pub fn ignores_defer_in_fragments_not_referenced_by_the_query(&self) {
        let wrapper = EngineExecutionContextWrapperImpl::new(ContextMocks::new()::engine_execution_context);
        let selections = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 123");
        assert_eq!("__typename".to_owned(), selections.engine_selection_set.selections().single().field_name);
    }

    pub fn rejects_defer_in_mutation_selections(&self) {
        let schema = MockSchema::mk("extend type Query { empty: Int } extend type Mutation { createUser: User } type User { id: ID }".to_owned());
        let wrapper = EngineExecutionContextWrapperImpl::new(ContextMocks::new(schema)::engine_execution_context);
        let error = todo!("translate CallExpression at Kotlin line 141");
        assert!(todo!("translate PostfixExpression at Kotlin line 149").contains("@defer is not allowed in ctx.query or ctx.mutation operations.".to_owned()), error.message);
    }

    pub fn rejects_defer_in_named_fragments_referenced_by_a_mutation(&self) {
        let schema = MockSchema::mk("extend type Query { empty: Int } extend type Mutation { createUser: User } type User { id: ID }".to_owned());
        let fragments = Parser::parse("fragment Outer on User { ...Inner } fragment Inner on User { ... on User @defer { id } }".to_owned())::get_definitions_of_type(todo!("translate ClassLiteralExpression at Kotlin line 157").java)::todo!("translate CallExpression at Kotlin line 157");
        let wrapper = EngineExecutionContextWrapperImpl::new(ContextMocks::new(schema)::engine_execution_context, fragments);
        let error = todo!("translate CallExpression at Kotlin line 160");
        assert!(todo!("translate PostfixExpression at Kotlin line 164").contains("@defer is not allowed in ctx.query or ctx.mutation operations.".to_owned()), error.message);
        assert!(todo!("translate PostfixExpression at Kotlin line 165").contains("Found: @defer in fragment 'Inner' at 1:".to_owned()), error.message);
    }

    pub fn ignores_defer_in_fragments_not_referenced_by_the_mutation(&self) {
        let schema = MockSchema::mk("extend type Query { empty: Int } extend type Mutation { createUser: User } type User { id: ID }".to_owned());
        let wrapper = EngineExecutionContextWrapperImpl::new(ContextMocks::new(schema)::engine_execution_context);
        let selections = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 173");
        assert_eq!("createUser".to_owned(), selections.engine_selection_set.selections().single().field_name);
    }

    pub fn query_materializes_the_grt_from_internal_selection_type_metadata(&self) { todo!("translate CallExpression at Kotlin line 187") }

    pub fn query_waits_for_engine_selection_materialization_before_returning_its_grt(&self) { todo!("translate CallExpression at Kotlin line 205") }

    pub fn mutation_materializes_the_grt_from_internal_selection_type_metadata(&self) { todo!("translate CallExpression at Kotlin line 228") }

    pub fn root_field_ref_with_no_arguments_calls_create_root_field_reference_with_empty_map(&self) {
        let ctx = mock_ctx();
        let root_field_ref = mock_root_field_ref();
        let eec = todo!("translate CallExpression at Kotlin line 248");
        let wrapper = EngineExecutionContextWrapperImpl::new(eec);
        let result = wrapper.root_field_ref(ctx, self.field_no_args, Arguments::no_arguments);
        assert_not_null(result);
        todo!("translate CallExpression at Kotlin line 256");
    }

    pub fn root_field_ref_with_input_like_base_passes_input_data_through_unchanged(&self) {
        let user_type = MockType::mk_node_object("User".to_owned());
        let input_data = map_of(todo!("translate BinaryExpression at Kotlin line 262"));
        let args = todo!("translate CallExpression at Kotlin line 263");
        let field_with_args = todo!("translate ObjectLiteralExpression at Kotlin line 268");
        let ctx = mock_ctx();
        let root_field_ref = mock_root_field_ref();
        let eec = todo!("translate CallExpression at Kotlin line 277");
        let wrapper = EngineExecutionContextWrapperImpl::new(eec);
        let result = wrapper.root_field_ref(ctx, field_with_args, args);
        assert_not_null(result);
        todo!("translate CallExpression at Kotlin line 285");
    }

    pub fn root_field_ref_with_unsupported_arguments_type_throws_framework_exception(&self) {
        let unsupported_args = todo!("translate ObjectLiteralExpression at Kotlin line 290");
        let field_with_args = todo!("translate ObjectLiteralExpression at Kotlin line 293");
        let ctx = mock_ctx();
        let eec = mockk();
        let wrapper = EngineExecutionContextWrapperImpl::new(eec);
        todo!("translate CallExpression at Kotlin line 305");
    }
}

// Kotlin line 311
pub trait MockRootFieldRef {

}

// Kotlin line 313
pub struct TestInputArgs {

}

impl TestInputArgs {
    pub fn new() -> Self {
        Self {  }
    }
}
