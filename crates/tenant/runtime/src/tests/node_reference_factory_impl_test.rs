// Draft only. Source core/tenant/runtime/src/test/kotlin/viaduct/tenant/runtime/internal/NodeReferenceFactoryImplTest.kt
use std::collections::{HashMap, HashSet};
use vd_tenant_api::global_id::GlobalID;
use vd_tenant_api::default_grt_conv_factory::DefaultGRTConvFactory;
use vd_tenant_api::internal_context::InternalContext;
use vd_tenant_api::tests::execution_context_mocks::MockInternalContext;
use vd_tenant_api::tests::mocks::MockReflectionLoader;
use vd_tenant_api::tests::mocks::MockType;
use vd_tenant_api::node_object::NodeObject;
use vd_engine_api::node_reference::NodeReference;
use vd_service_api::global_id_codec::GlobalIDCodec;
use vd_service_api::global_id_codec_default::GlobalIDCodecDefault;
use crate::tests::global_id_test_schema::GlobalIdTestSchema;

// Kotlin line 28
pub struct NodeReferenceFactoryImplTest {

}

impl NodeReferenceFactoryImplTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn node_ref_returns_a_node_reference(&self) { todo!("translate CallExpression at Kotlin line 32") }

    fn create_mock_internal_context(&self, global_id_codec: GlobalIDCodec) -> InternalContext { MockInternalContext::new(GlobalIdTestSchema::schema, global_id_codec, MockReflectionLoader::new(User::reflection)) }

    fn create_default_node_reference(&self, global_id_impl: GlobalID<NodeObject>, graphql_object_type: GraphQLObjectType, global_id_codec: GlobalIDCodec) -> NodeReference {
        return todo!("translate ObjectLiteralExpression at Kotlin line 59");
    }

    pub fn node_ref_valid_user_type_with_proper_constructor_succeeds(&self) {
        let global_id = GlobalID::new(User::reflection, "123".to_owned());
        let node_engine_object_data = create_default_node_reference(global_id);
        let node_reference_factory: Box<dyn Fn(String, GraphQLObjectType) -> NodeReference> = todo!("translate LambdaExpression at Kotlin line 73");
        let factory = NodeReferenceGRTFactoryImpl::new(node_reference_factory);
        let internal_context = create_mock_internal_context();
        let result = factory.node_ref(global_id, internal_context);
        assert_not_null(result, "nodeRef should return a non-null result for valid NodeObject type".to_owned());
        assert_eq!(todo!("translate ClassLiteralExpression at Kotlin line 83"), todo!("translate ClassLiteralExpression at Kotlin line 83"), "Result should be an instance of User".to_owned());
    }

    pub fn node_ref_type_name_not_found_in_schema_throws_exception(&self) {
        let invalid_name_user_type = MockType::new("TypeThatDoesNotExist".to_owned(), todo!("translate ClassLiteralExpression at Kotlin line 88"));
        let global_id = GlobalID::new(invalid_name_user_type, "123".to_owned());
        create_default_node_reference(global_id, GraphQLObjectType::new_object()::name("FakeObject".to_owned())::build());
        let node_reference_factory: Box<dyn Fn(String, GraphQLObjectType) -> NodeReference> = todo!("translate LambdaExpression at Kotlin line 95");
        let factory = NodeReferenceGRTFactoryImpl::new(node_reference_factory);
        let internal_context = create_mock_internal_context();
        todo!("translate CallExpression at Kotlin line 102");
    }

    pub fn node_ref_type_is_invalid_throws_exception_for_constructor_not_found(&self) {
        let user_name_invalid_type = MockType::new("User".to_owned(), todo!("translate ClassLiteralExpression at Kotlin line 109"));
        let global_id = GlobalID::new(user_name_invalid_type, "123".to_owned());
        let node_reference_factory: Box<dyn Fn(String, GraphQLObjectType) -> NodeReference> = todo!("translate LambdaExpression at Kotlin line 111");
        let factory = NodeReferenceGRTFactoryImpl::new(node_reference_factory);
        let internal_context = create_mock_internal_context();
        todo!("translate CallExpression at Kotlin line 118");
    }

    pub fn node_ref_user_returned_from_function_can_get_the_id(&self) {
        let internal_id = "123".to_owned();
        let global_id = GlobalID::new(User::reflection, internal_id);
        let node_reference_factory: Box<dyn Fn(String, GraphQLObjectType) -> NodeReference> = todo!("translate LambdaExpression at Kotlin line 127");
        let factory = NodeReferenceGRTFactoryImpl::new(node_reference_factory);
        let internal_context = create_mock_internal_context();
        let user = factory.node_ref(global_id, internal_context);
        todo!("translate CallExpression at Kotlin line 136");
    }
}
