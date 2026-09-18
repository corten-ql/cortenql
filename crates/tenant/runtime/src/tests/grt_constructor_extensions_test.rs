// Draft only. Source core/tenant/runtime/src/test/kotlin/viaduct/tenant/runtime/GRTConstructorExtensionsTest.kt
use std::collections::{HashMap, HashSet};
use vd_tenant_api::internal_context::InternalContext;
use vd_tenant_api::tests::execution_context_mocks::MockInternalContext;
use vd_tenant_api::arguments::Arguments;
use vd_tenant_api::composite_output::CompositeOutput;
use vd_tenant_api::input::Input;
use vd_tenant_api::input_like::InputLike;
use vd_tenant_api::object::Object;
use vd_engine_api::engine_object::EngineObject;
use vd_engine_api::engine_object_data::EngineObjectData;
use vd_engine_api::tests::mocks::create_engine_object_data;
use vd_engine_api::tests::mocks::create_schema;

// Kotlin line 29
pub struct GRTConstructorExtensionsTest {
    pub schema: Inferred,
    pub ictx: Inferred,
    pub type_type: Inferred,
    pub fake_eod: Inferred,
    pub fake_input_data: Inferred,
}

impl GRTConstructorExtensionsTest {
    pub fn new() -> Self {
        Self { schema: create_schema(todo!("translate StringTemplateExpression at Kotlin line 192").trim_indent()), ictx: MockInternalContext::new(self.schema), type_type: self.schema.schema.get_object_type("Type".to_owned()), fake_eod: create_engine_object_data(self.type_type, map_of(todo!("translate BinaryExpression at Kotlin line 205"), todo!("translate BinaryExpression at Kotlin line 205"))), fake_input_data: map_of(todo!("translate BinaryExpression at Kotlin line 256")) }
    }

    pub fn assert_valid<T>(&self) {
        assert_not_null(todo!("translate ClassLiteralExpression at Kotlin line 34").get_grt_constructor());
    }

    pub fn get_grt_constructor_with_valid_arguments_constructor_succeeds(&self) {
        assert_valid();
    }

    pub fn get_grt_constructor_with_fake_arguments_succeeds(&self) {
        assert_valid();
    }

    pub fn get_grt_constructor_with_valid_input_constructor_succeeds(&self) {
        assert_valid();
    }

    pub fn get_grt_constructor_with_valid_object_constructor_succeeds(&self) {
        assert_valid();
    }

    pub fn get_grt_constructor_with_fake_object_succeeds(&self) {
        assert_valid();
    }

    pub fn get_grt_constructor_with_fake_query_succeeds(&self) {
        assert_valid();
    }

    pub fn assert_fails_with<T>(&self, msg_fragment: String) {
        let exception = todo!("translate CallExpression at Kotlin line 87");
        assert!(todo!("translate SafeQualifiedExpression at Kotlin line 90").unwrap_or_else(|| false));
    }

    pub fn get_grt_constructor_with_no_arguments_throws_illegal_argument_exception(&self) {
        assert_fails_with("NoArguments".to_owned());
    }

    pub fn get_grt_constructor_on_arguments_with_no_primary_constructor_throws_illegal_argument_exception(&self) {
        assert_fails_with("Primary constructor".to_owned());
    }

    pub fn get_grt_constructor_on_arguments_with_wrong_parameter_types_throws_illegal_argument_exception(&self) {
        assert_fails_with("Primary constructor".to_owned());
    }

    pub fn get_grt_constructor_on_arguments_with_two_parameters_throws_illegal_argument_exception(&self) {
        assert_fails_with("Primary constructor".to_owned());
    }

    pub fn get_grt_constructor_on_arguments_with_four_parameters_throws_illegal_argument_exception(&self) {
        assert_fails_with("Primary constructor".to_owned());
    }

    pub fn get_grt_constructor_on_object_with_no_primary_constructor_throws_illegal_argument_exception(&self) {
        assert_fails_with("Primary constructor".to_owned());
    }

    pub fn get_grt_constructor_on_object_with_wrong_parameter_types_throws_illegal_argument_exception(&self) {
        assert_fails_with("Primary constructor".to_owned());
    }

    pub fn get_grt_constructor_on_object_with_one_parameter_throws_illegal_argument_exception(&self) {
        assert_fails_with("Primary constructor".to_owned());
    }

    pub fn get_grt_constructor_on_object_with_three_parameters_throws_illegal_argument_exception(&self) {
        assert_fails_with("Primary constructor".to_owned());
    }

    pub fn get_grt_constructor_with_wrong_grt_tag_throws_illegal_argument_exception(&self) {
        assert_fails_with("is not in".to_owned());
    }

    pub fn test_a_corner_case_of_require_valid_grt_constructor_for(&self) {
        let exception = todo!("translate CallExpression at Kotlin line 182");
        assert!(todo!("translate PostfixExpression at Kotlin line 187").contains("Return type".to_owned()));
    }

    pub fn to_object_grt_succeeds_for_fake_object(&self) {
        let o = self.fake_eod.to_object_grt(self.ictx, todo!("translate ClassLiteralExpression at Kotlin line 215"));
        o.should_be_instance_of();
        todo!("translate CallExpression at Kotlin line 217");
    }

    pub fn to_object_grt_succeeds_for_fake_query(&self) {
        let o = self.fake_eod.to_object_grt(self.ictx, todo!("translate ClassLiteralExpression at Kotlin line 224"));
        o.should_be_instance_of();
        todo!("translate CallExpression at Kotlin line 226");
    }

    pub fn to_object_grt_throws_iae_when_kcls_name_does_not_match_object_type_name(&self) {
        let exception = todo!("translate CallExpression at Kotlin line 233");
        assert!(todo!("translate PostfixExpression at Kotlin line 236").contains("does not match".to_owned()));
    }

    pub fn to_object_grt_throws_iae_when_kcls_is_input_type_with_matching_name_type_erasure_test(&self) {
        let exception = todo!("translate CallExpression at Kotlin line 248");
        assert!(todo!("translate PostfixExpression at Kotlin line 252").contains("is not in".to_owned()));
    }

    pub fn to_input_like_grt_succeeds_for_fake_arguments(&self) {
        let args = self.fake_input_data.to_input_like_grt(self.ictx, todo!("translate ClassLiteralExpression at Kotlin line 260"));
        args.should_be_instance_of();
        assert_eq!(99, args.get("i".to_owned()));
    }

    pub fn to_input_like_grt_returns_no_arguments_singleton_for_no_arguments(&self) {
        let args = HashMap::new()::to_input_like_grt(self.ictx, todo!("translate ClassLiteralExpression at Kotlin line 267"));
        assert_same(Arguments::no_arguments, args);
    }

    pub fn to_input_like_grt_throws_iae_when_input_kcls_name_does_not_match_schema(&self) {
        let exception = todo!("translate CallExpression at Kotlin line 273");
        assert!(todo!("translate PostfixExpression at Kotlin line 276").contains("does not exist in schema".to_owned()));
    }

    pub fn to_input_like_grt_throws_iae_when_arguments_called_without_type_name_and_field_name(&self) {
        let exception = todo!("translate CallExpression at Kotlin line 281");
        assert!(todo!("translate PostfixExpression at Kotlin line 284").contains("typeName is required".to_owned()));
    }

    pub fn to_input_like_grt_throws_iae_when_kcls_is_object_type_with_matching_name_type_erasure_test(&self) {
        let exception = todo!("translate CallExpression at Kotlin line 295");
        assert!(todo!("translate PostfixExpression at Kotlin line 299").contains("is not in".to_owned()));
    }
}

pub struct GRTConstructorExtensionsTest_ValidArguments {
    pub ctx: InternalContext,
    pub args: HashMap<String, Option<KotlinAny>>,
    pub input_type: GraphQLInputObjectType,
}

impl GRTConstructorExtensionsTest_ValidArguments {
    pub fn new(ctx: InternalContext, args: HashMap<String, Option<KotlinAny>>, input_type: GraphQLInputObjectType) -> Self {
        Self { ctx, args, input_type }
    }
}

pub struct GRTConstructorExtensionsTest_ValidInput {
    pub ctx: InternalContext,
    pub args: HashMap<String, Option<KotlinAny>>,
    pub input_type: GraphQLInputObjectType,
}

impl GRTConstructorExtensionsTest_ValidInput {
    pub fn new(ctx: InternalContext, args: HashMap<String, Option<KotlinAny>>, input_type: GraphQLInputObjectType) -> Self {
        Self { ctx, args, input_type }
    }
}

pub struct GRTConstructorExtensionsTest_ValidObject {
    pub ctx: InternalContext,
    pub eod: EngineObject,
}

impl GRTConstructorExtensionsTest_ValidObject {
    pub fn new(ctx: InternalContext, eod: EngineObject) -> Self {
        Self { ctx, eod }
    }
}

pub struct GRTConstructorExtensionsTest_InvalidArgumentsNoConstructor {

}

impl GRTConstructorExtensionsTest_InvalidArgumentsNoConstructor {
    pub fn new() -> Self {
        Self {  }
    }
}

pub struct GRTConstructorExtensionsTest_InvalidArgumentsWrongParams {
    pub ctx: InternalContext,
    pub args: HashMap<String, Option<KotlinAny>>,
    pub input_type: String,
}

impl GRTConstructorExtensionsTest_InvalidArgumentsWrongParams {
    pub fn new(ctx: InternalContext, args: HashMap<String, Option<KotlinAny>>, input_type: String) -> Self {
        Self { ctx, args, input_type }
    }
}

pub struct GRTConstructorExtensionsTest_InvalidArgumentsTwoParams {
    pub ctx: InternalContext,
    pub args: HashMap<String, Option<KotlinAny>>,
}

impl GRTConstructorExtensionsTest_InvalidArgumentsTwoParams {
    pub fn new(ctx: InternalContext, args: HashMap<String, Option<KotlinAny>>) -> Self {
        Self { ctx, args }
    }
}

pub struct GRTConstructorExtensionsTest_InvalidArgumentsFourParams {
    pub ctx: InternalContext,
    pub args: HashMap<String, Option<KotlinAny>>,
    pub input_type: GraphQLInputObjectType,
    pub extra: String,
}

impl GRTConstructorExtensionsTest_InvalidArgumentsFourParams {
    pub fn new(ctx: InternalContext, args: HashMap<String, Option<KotlinAny>>, input_type: GraphQLInputObjectType, extra: String) -> Self {
        Self { ctx, args, input_type, extra }
    }
}

pub struct GRTConstructorExtensionsTest_InvalidObjectNoConstructor {

}

impl GRTConstructorExtensionsTest_InvalidObjectNoConstructor {
    pub fn new() -> Self {
        Self {  }
    }
}

pub struct GRTConstructorExtensionsTest_InvalidObjectWrongParams {
    pub value: String,
}

impl GRTConstructorExtensionsTest_InvalidObjectWrongParams {
    pub fn new(value: String) -> Self {
        Self { value }
    }
}

pub struct GRTConstructorExtensionsTest_InvalidObjectOneParam {
    pub ctx: InternalContext,
}

impl GRTConstructorExtensionsTest_InvalidObjectOneParam {
    pub fn new(ctx: InternalContext) -> Self {
        Self { ctx }
    }
}

pub struct GRTConstructorExtensionsTest_InvalidObjectThreeParams {
    pub ctx: InternalContext,
    pub eod: EngineObjectData,
    pub extra: String,
}

impl GRTConstructorExtensionsTest_InvalidObjectThreeParams {
    pub fn new(ctx: InternalContext, eod: EngineObjectData, extra: String) -> Self {
        Self { ctx, eod, extra }
    }
}

pub struct GRTConstructorExtensionsTest_InvalidType {
    pub ctx: InternalContext,
    pub eod: EngineObject,
}

impl GRTConstructorExtensionsTest_InvalidType {
    pub fn new(ctx: InternalContext, eod: EngineObject) -> Self {
        Self { ctx, eod }
    }
}

pub struct GRTConstructorExtensionsTest_Type {
    pub ctx: InternalContext,
    pub args: HashMap<String, Option<KotlinAny>>,
    pub input_type: GraphQLInputObjectType,
}

impl GRTConstructorExtensionsTest_Type {
    pub fn new(ctx: InternalContext, args: HashMap<String, Option<KotlinAny>>, input_type: GraphQLInputObjectType) -> Self {
        Self { ctx, args, input_type }
    }
}

pub struct GRTConstructorExtensionsTest_InputType {
    pub ctx: InternalContext,
    pub eod: EngineObject,
}

impl GRTConstructorExtensionsTest_InputType {
    pub fn new(ctx: InternalContext, eod: EngineObject) -> Self {
        Self { ctx, eod }
    }
}
