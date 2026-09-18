// Draft only. Source core/tenant/runtime/src/test/kotlin/viaduct/tenant/runtime/TenantApiValueNormalizerTest.kt
use std::collections::{HashMap, HashSet};
use vd_tenant_api::global_id::GlobalID;
use vd_tenant_api::input_like_base::InputLikeBase;
use vd_tenant_api::internal_context::InternalContext;
use vd_tenant_api::tests::execution_context_mocks::MockInternalContext;
use vd_tenant_api::tests::mocks::MockReflectionLoader;
use vd_tenant_api::tests::mocks::MockType;
use vd_tenant_api::tests::mocks::test_global_id;
use vd_tenant_api::object::Object;
use vd_engine_api::tests::mocks::MockSchema;
use vd_shared_errors::exceptions::TenantUsageException;
use vd_service_api::global_id_codec_default::GlobalIDCodecDefault;
use crate::tests::input_value_normalizer_test_fixtures::NormalizedValue;
use crate::tests::input_value_normalizer_test_fixtures::normalized_variables;

// Kotlin line 34
pub struct TenantApiValueNormalizerTest {
    global_id_codec: Inferred,
    reflection_loader: Inferred,
    context: Inferred,
    input_type: Inferred,
}

impl TenantApiValueNormalizerTest {
    pub fn new() -> Self {
        Self { global_id_codec: GlobalIDCodecDefault, reflection_loader: MockReflectionLoader::new(), context: MockInternalContext::new(MockSchema::minimal, self.global_id_codec, self.reflection_loader), input_type: GraphQLInputObjectType::new_input_object()::name("TestInput".to_owned())::build() }
    }

    pub fn normalizes_nested_tenant_api_values_from_raw_maps_for_engine_variables(&self) {
        let user_type = MockType::mk_node_object("User".to_owned());
        let global_id = GlobalID::new(user_type, "1234".to_owned());
        let serialized_global_id = user_type.test_global_id("1234".to_owned());
        let nested_input_data = map_of(todo!("translate BinaryExpression at Kotlin line 46"), todo!("translate BinaryExpression at Kotlin line 47"));
        let input_data = map_of(todo!("translate BinaryExpression at Kotlin line 50"), todo!("translate BinaryExpression at Kotlin line 51"), todo!("translate BinaryExpression at Kotlin line 52"), todo!("translate BinaryExpression at Kotlin line 53"));
        let input = TestInput::new(self.context, self.input_type, input_data);
        assert_eq!(map_of(todo!("translate BinaryExpression at Kotlin line 63"), todo!("translate BinaryExpression at Kotlin line 64"), todo!("translate BinaryExpression at Kotlin line 68"), todo!("translate BinaryExpression at Kotlin line 69"), todo!("translate BinaryExpression at Kotlin line 70")), TenantApiInputValueNormalizer::normalize_variables_for_engine(map_of(todo!("translate BinaryExpression at Kotlin line 74"), todo!("translate BinaryExpression at Kotlin line 75"), todo!("translate BinaryExpression at Kotlin line 79"), todo!("translate BinaryExpression at Kotlin line 80"), todo!("translate BinaryExpression at Kotlin line 81")), self.global_id_codec));
    }

    pub fn does_not_recursively_normalize_input_like_base_input_data(&self) {
        let user_type = MockType::mk_node_object("User".to_owned());
        let global_id = GlobalID::new(user_type, "1234".to_owned());
        let input_data = map_of(todo!("translate BinaryExpression at Kotlin line 93"), todo!("translate BinaryExpression at Kotlin line 94"));
        let input = TestInput::new(self.context, self.input_type, input_data);
        assert_eq!(map_of(todo!("translate BinaryExpression at Kotlin line 99")), TenantApiInputValueNormalizer::normalize_variables_for_engine(map_of(todo!("translate BinaryExpression at Kotlin line 101")), self.global_id_codec));
    }

    pub fn normalizes_arbitrary_nested_tenant_api_values_from_raw_maps_for_engine_variables(&self) { todo!("translate CallExpression at Kotlin line 109") }

    pub fn rejects_unsupported_tenant_api_grt_values(&self) {
        let exception = todo!("translate CallExpression at Kotlin line 120");
        assert!(todo!("translate PostfixExpression at Kotlin line 127").contains("Unsupported Tenant API value in engine variables".to_owned()));
    }

    fn tenant_api_leaf(&self) -> Arb<NormalizedValue> { todo!("translate CallExpression at Kotlin line 131") }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TenantApiValueNormalizerTest_TestStatus {
    ACTIVE
}

pub struct TenantApiValueNormalizerTest_TestInput {
    pub context: InternalContext,
    pub graph_ql_input_object_type: GraphQLInputObjectType,
    pub input_data: HashMap<String, Option<KotlinAny>>,
}

impl TenantApiValueNormalizerTest_TestInput {
    pub fn new(context: InternalContext, graph_ql_input_object_type: GraphQLInputObjectType, input_data: HashMap<String, Option<KotlinAny>>) -> Self {
        Self { context, graph_ql_input_object_type, input_data }
    }
}
