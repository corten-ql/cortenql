// Draft only. Source core/tenant/runtime/src/test/kotlin/viaduct/tenant/runtime/internal/CachingGRTConvFactoryTest.kt
use std::collections::{HashMap, HashSet};
use vd_tenant_api::grt_conv_factory::GRTConvFactory;
use vd_tenant_api::internal_context::InternalContext;
use vd_tenant_api::key_mapping::KeyMapping;
use vd_tenant_api::tests::execution_context_mocks::MockInternalContext;
use vd_shared_apiannotations::internal_api::InternalApi;
use vd_engine_api::engine_selection_set::EngineSelectionSet;
use vd_engine_api::tests::mocks::MockSchema;
use vd_engine_api::tests::mocks::create_engine_selection_set;
use vd_engine_api::selections_parser::SelectionsParser;
use vd_shared_mapping::conv::Conv;
use vd_shared_mapping::ir::IR;

// Kotlin line 29
pub struct CachingGRTConvFactoryTest {
    schema: Inferred,
    ctx: Inferred,
}

impl CachingGRTConvFactoryTest {
    pub fn new() -> Self {
        Self { schema: MockSchema::mk("extend type Query { o1: O1 }\ntype O1 { name: String }".to_owned()), ctx: MockInternalContext::new(self.schema) }
    }

    fn mk_conv(&self) -> Inferred { Conv::new(todo!("translate LambdaExpression at Kotlin line 33"), todo!("translate LambdaExpression at Kotlin line 33")) }

    fn mk_underlying(&self) -> GRTConvFactory { todo!("translate ObjectLiteralExpression at Kotlin line 36") }

    fn named_type(&self, name: String) -> GraphQLObjectType { GraphQLObjectType::new_object()::name(name)::build() }

    fn input_field(&self, name: String) -> GraphQLInputObjectField { GraphQLInputObjectField::new_input_object_field()::name(name)::type_(GraphQLString)::build() }

    pub fn create_without_selection_set_is_cached_by_type_name(&self) {
        let factory = CachingGRTConvFactory::new(mk_underlying());
        let type_ = named_type("O1".to_owned());
        let conv1 = factory.create(self.ctx, type_, None);
        let conv2 = factory.create(self.ctx, type_, None);
        assert_same(conv1, conv2);
    }

    pub fn create_with_selection_set_is_not_cached(&self) {
        let factory = CachingGRTConvFactory::new(mk_underlying());
        let type_ = named_type("O1".to_owned());
        let ss = create_engine_selection_set(SelectionsParser::parse("O1".to_owned(), "name".to_owned()), self.schema, HashMap::new());
        let conv1 = factory.create(self.ctx, type_, ss);
        let conv2 = factory.create(self.ctx, type_, ss);
        assert_not_same(conv1, conv2);
    }

    pub fn separate_factory_instances_have_independent_caches(&self) {
        let type_ = named_type("O1".to_owned());
        let underlying = mk_underlying();
        let conv1 = CachingGRTConvFactory::new(underlying)::create(self.ctx, type_, None);
        let conv2 = CachingGRTConvFactory::new(underlying)::create(self.ctx, type_, None);
        assert_not_same(conv1, conv2);
    }

    pub fn input_field_conv_is_cached(&self) {
        let factory = CachingGRTConvFactory::new(mk_underlying());
        let field = input_field("x".to_owned());
        assert_same(factory.create_for_input_field(self.ctx, field), factory.create_for_input_field(self.ctx, field));
    }

    pub fn different_input_fields_are_cached_independently(&self) {
        let conv1 = CachingGRTConvFactory::new(mk_underlying())::create_for_input_field(self.ctx, input_field("x".to_owned()));
        let conv2 = CachingGRTConvFactory::new(mk_underlying())::create_for_input_field(self.ctx, input_field("y".to_owned()));
        assert_not_same(conv1, conv2);
    }

    pub fn different_key_mappings_produce_separate_cache_entries(&self) {
        let factory = CachingGRTConvFactory::new(mk_underlying());
        let type_ = named_type("O1".to_owned());
        let conv1 = factory.create(self.ctx, type_, None, KeyMapping::field_name_to_field_name);
        let conv2 = factory.create(self.ctx, type_, None, KeyMapping::field_name_to_selection);
        assert_not_same(conv1, conv2);
    }

    pub fn concurrent_access_does_not_throw(&self) { todo!("translate CallExpression at Kotlin line 113") }
}
