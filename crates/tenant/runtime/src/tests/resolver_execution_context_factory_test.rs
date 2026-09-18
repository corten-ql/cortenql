// Draft only. Source core/tenant/runtime/src/test/kotlin/viaduct/tenant/runtime/context/factory/ResolverExecutionContextFactoryTest.kt
use std::collections::{HashMap, HashSet};
use vd_tenant_api::field_resolver_base::FieldResolverBase;
use vd_tenant_api::mutation_resolver_base::MutationResolverBase;
use vd_tenant_api::resolver_base::ResolverBase;
use vd_tenant_api::field_execution_context::FieldExecutionContext;
use vd_tenant_api::mutation_field_execution_context::MutationFieldExecutionContext;
use vd_tenant_api::default_grt_conv_factory::DefaultGRTConvFactory;
use vd_tenant_api::tests::mocks::MockReflectionLoader;
use vd_tenant_api::tests::mocks::test_global_id;
use vd_tenant_api::type_::Type;
use vd_tenant_api::arguments::Arguments;
use vd_tenant_api::composite_output::CompositeOutput;
use vd_tenant_api::mutation::Mutation;
use vd_tenant_api::node_object::NodeObject;
use vd_tenant_api::object::Object;
use vd_tenant_api::query::Query;
use vd_engine_api::tests::mocks::MockSchema;
use vd_engine_runtime::tests::context_mocks::ContextMocks;
use crate::fake_grt::FakeMutation;
use crate::fake_grt::FakeObject;
use crate::fake_grt::FakeQuery;

// Kotlin line 31
pub struct ResolverExecutionContextFactoryTest {
    query_reflection: Inferred,
    mutation_reflection: Inferred,
    test_node_reflection: Inferred,
    reflection_loader: Inferred,
    schema: Inferred,
}

impl ResolverExecutionContextFactoryTest {
    pub fn new() -> Self {
        Self { query_reflection: todo!("translate ObjectLiteralExpression at Kotlin line 47"), mutation_reflection: todo!("translate ObjectLiteralExpression at Kotlin line 52"), test_node_reflection: todo!("translate ObjectLiteralExpression at Kotlin line 57"), reflection_loader: MockReflectionLoader::new(self.query_reflection, self.mutation_reflection, self.test_node_reflection), schema: MockSchema::mk(todo!("translate StringTemplateExpression at Kotlin line 65").trim_indent()) }
    }

    pub fn node_execution_context_factory_successful_construction_with_valid_resolver_base(&self) {
        let factory = NodeExecutionContextFactory::new(self.reflection_loader, Type::of_class(todo!("translate ClassLiteralExpression at Kotlin line 90")), DefaultGRTConvFactory);
        assert_not_null(factory);
        let context_mocks = ContextMocks::new(self.schema);
        let test_node_id = self.test_node_reflection.test_global_id("test-id-123".to_owned());
        assert_not_null(factory(context_mocks.engine_execution_context, mockk(true), None, test_node_id));
    }

    pub fn field_execution_context_factory_of_successful_construction_for_field_resolver(&self) {
        let factory = FieldExecutionContextFactory::of(todo!("translate ClassLiteralExpression at Kotlin line 119").java, self.reflection_loader, self.schema, "Query".to_owned(), "testField".to_owned(), DefaultGRTConvFactory);
        let context_mocks = ContextMocks::new(self.schema);
        let result = factory(context_mocks.engine_execution_context, None, None, HashMap::new());
        result.should_be_instance_of();
    }

    pub fn field_execution_context_factory_of_successful_construction_for_mutation_resolver(&self) {
        let factory = FieldExecutionContextFactory::of(todo!("translate ClassLiteralExpression at Kotlin line 144").java, self.reflection_loader, self.schema, "Mutation".to_owned(), "testMutation".to_owned(), DefaultGRTConvFactory);
        let context_mocks = ContextMocks::new(self.schema);
        let result = factory(context_mocks.engine_execution_context, None, None, HashMap::new());
        result.should_be_instance_of();
    }

    pub fn field_execution_context_factory_of_fails_for_missing_field_coordinate(&self) {
        let exception = todo!("translate CallExpression at Kotlin line 166");
        assert_not_null(exception.message);
        assert!(todo!("translate PostfixExpression at Kotlin line 178").starts_with("Called on a missing field coordinate".to_owned()));
    }

    pub fn field_execution_context_factory_of_fails_for_unsupported_resolver_base(&self) {
        todo!("translate CallExpression at Kotlin line 183");
    }

    pub fn field_execution_context_factory_constructor_constructs_field_execution_context(&self) {
        let factory = FieldExecutionContextFactory::new(todo!("translate ClassLiteralExpression at Kotlin line 204").java, self.reflection_loader, Type::of_class(todo!("translate ClassLiteralExpression at Kotlin line 206")), todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 207"), todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 208"), todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 209"), DefaultGRTConvFactory);
        let context_mocks = ContextMocks::new(self.schema);
        let result = factory(context_mocks.engine_execution_context, None, None, HashMap::new());
        result.should_be_instance_of();
    }

    pub fn field_execution_context_factory_constructor_constructs_mutation_field_execution_context(&self) {
        let factory = FieldExecutionContextFactory::new(todo!("translate ClassLiteralExpression at Kotlin line 228").java, self.reflection_loader, Type::of_class(todo!("translate ClassLiteralExpression at Kotlin line 230")), todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 231"), todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 232"), todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 233"), DefaultGRTConvFactory);
        let context_mocks = ContextMocks::new(self.schema);
        let result = factory(context_mocks.engine_execution_context, None, None, HashMap::new());
        result.should_be_instance_of();
    }
}

pub struct ResolverExecutionContextFactoryTest_TestNode {
    pub internal_id: String,
}

impl ResolverExecutionContextFactoryTest_TestNode {
    pub fn new(internal_id: String) -> Self {
        Self { internal_id }
    }
}

pub struct ResolverExecutionContextFactoryTest_FakeFieldResolverBase {

}

impl ResolverExecutionContextFactoryTest_FakeFieldResolverBase {
    pub fn new() -> Self {
        Self {  }
    }
}

pub struct ResolverExecutionContextFactoryTest_FakeMutationResolverBase {

}

impl ResolverExecutionContextFactoryTest_FakeMutationResolverBase {
    pub fn new() -> Self {
        Self {  }
    }
}

pub struct ResolverExecutionContextFactoryTest_UnsupportedFieldResolverBase {

}

impl ResolverExecutionContextFactoryTest_UnsupportedFieldResolverBase {
    pub fn new() -> Self {
        Self {  }
    }
}
