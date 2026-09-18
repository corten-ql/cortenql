// Draft only. Source core/tenant/codegen/src/test/kotlin/viaduct/api/grts/ExerciserTestGrts.kt
use std::collections::{HashMap, HashSet};
use vd_tenant_api::execution_context::ExecutionContext;
use vd_tenant_api::field_impl::FieldImpl;
use vd_tenant_api::input_like_base::InputLikeBase;
use vd_tenant_api::input_type_factory::InputTypeFactory;
use vd_tenant_api::input_value_builder::InputValueBuilder;
use vd_tenant_api::internal_context::InternalContext;
use vd_tenant_api::object_base::ObjectBase;
use vd_tenant_api::internal_context::internal;
use vd_tenant_api::type_::Type;
use vd_tenant_api::type_::TypeFields;
use vd_tenant_api::arguments::Arguments;
use vd_tenant_api::enum_::Enum;
use vd_tenant_api::input::Input;
use vd_tenant_api::object::Object;
use vd_engine_api::engine_object::EngineObject;

// Kotlin line 21
pub struct ObjectV2 {
    pub context: InternalContext,
    pub engine_object: EngineObject,
}

impl ObjectV2 {
    pub fn new(context: InternalContext, engine_object: EngineObject) -> Self {
        Self { context, engine_object }
    }

    pub async fn get_string_field_or_throw(&self, alias: Option<String>) -> String {
        return get_strict_internal("stringField".to_owned(), todo!("translate ClassLiteralExpression at Kotlin line 29"), alias);
    }

    pub async fn get_string_field_or_throw(&self) -> String {
        return get_string_field_or_throw(None);
    }

    pub async fn get_int_field_or_throw(&self, alias: Option<String>) -> i32 {
        return get_strict_internal("intField".to_owned(), todo!("translate ClassLiteralExpression at Kotlin line 37"), alias);
    }

    pub async fn get_int_field_or_throw(&self) -> i32 {
        return get_int_field_or_throw(None);
    }

    pub async fn get_list_field_or_throw(&self, alias: Option<String>) -> Option<Vec<Option<String>>> {
        return get_strict_internal("listField".to_owned(), todo!("translate ClassLiteralExpression at Kotlin line 45"), alias);
    }

    pub async fn get_list_field_or_throw(&self) -> Option<Vec<Option<String>>> {
        return get_list_field_or_throw(None);
    }

    pub async fn get_nested_list_field_or_throw(&self, alias: Option<String>) -> Option<Vec<Option<Vec<Option<String>>>>> {
        return get_strict_internal("nestedListField".to_owned(), todo!("translate ClassLiteralExpression at Kotlin line 53"), alias);
    }

    pub async fn get_nested_list_field_or_throw(&self) -> Option<Vec<Option<Vec<Option<String>>>>> {
        return get_nested_list_field_or_throw(None);
    }
}

pub struct ObjectV2_of {

}

impl ObjectV2_of {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn invoke(&self, context: ExecutionContext, block: Inferred) -> ObjectV2 { Builder::new(context)::apply(block)::build() }
}

pub struct ObjectV2_Builder {
    pub context: ExecutionContext,
}

impl ObjectV2_Builder {
    pub fn new(context: ExecutionContext) -> Self {
        Self { context }
    }

    pub fn string_field(&self, string_field: String) -> Builder {
        put_internal("stringField".to_owned(), string_field);
        return self;
    }

    pub fn int_field(&self, int_field: Option<i32>) -> Builder {
        put("intField".to_owned(), int_field);
        return self;
    }

    pub fn list_field(&self, list_field: Option<Vec<Option<String>>>) -> Builder {
        put("listField".to_owned(), list_field);
        return self;
    }

    pub fn nested_list_field(&self, nested_list_field: Option<Vec<Option<Vec<Option<String>>>>>) -> Builder {
        put("nestedListField".to_owned(), nested_list_field);
        return self;
    }

    pub fn build(&self) -> Inferred { ObjectV2::new(context, build_engine_object_data()) }
}

pub struct ObjectV2_Reflection {
    pub kcls: Inferred,
    pub name: String,
}

impl ObjectV2_Reflection {
    pub fn new() -> Self {
        Self { kcls: todo!("translate ClassLiteralExpression at Kotlin line 97"), name: "ObjectV2".to_owned() }
    }
}

pub struct ObjectV2_Fields {
    pub typename: Inferred,
    pub int_field: Inferred,
    pub string_field: Inferred,
    pub list_field: Inferred,
    pub nested_list_field: Inferred,
}

impl ObjectV2_Fields {
    pub fn new() -> Self {
        Self { typename: FieldImpl::new("__typename".to_owned(), Reflection), int_field: FieldImpl::new("intField".to_owned(), Reflection), string_field: FieldImpl::new("stringField".to_owned(), Reflection), list_field: FieldImpl::new("listField".to_owned(), Reflection), nested_list_field: FieldImpl::new("nestedListField".to_owned(), Reflection) }
    }
}

// Kotlin line 110
pub struct MissingBuilderObjectV2 {
    pub context: InternalContext,
    pub engine_object: EngineObject,
}

impl MissingBuilderObjectV2 {
    pub fn new(context: InternalContext, engine_object: EngineObject) -> Self {
        Self { context, engine_object }
    }

    pub async fn get_string_field_or_throw(&self, alias: Option<String>) -> String {
        return get_strict_internal("stringField".to_owned(), todo!("translate ClassLiteralExpression at Kotlin line 115"), alias);
    }

    pub async fn get_string_field_or_throw(&self) -> String {
        return get_string_field_or_throw(None);
    }
}

// Kotlin line 123
pub struct MissingGetterObjectV2 {
    pub context: InternalContext,
    pub engine_object: EngineObject,
}

impl MissingGetterObjectV2 {
    pub fn new(context: InternalContext, engine_object: EngineObject) -> Self {
        Self { context, engine_object }
    }
}

pub struct MissingGetterObjectV2_Builder {
    pub context: ExecutionContext,
}

impl MissingGetterObjectV2_Builder {
    pub fn new(context: ExecutionContext) -> Self {
        Self { context }
    }

    pub fn string_field(&self, string_field: String) -> Builder {
        put("stringField".to_owned(), string_field);
        return self;
    }

    pub fn build(&self) -> Inferred { MissingGetterObjectV2::new(context, build_engine_object_data()) }
}

// Kotlin line 142
pub struct MissingDefaultGetterObjectV2 {
    pub context: InternalContext,
    pub engine_object: EngineObject,
}

impl MissingDefaultGetterObjectV2 {
    pub fn new(context: InternalContext, engine_object: EngineObject) -> Self {
        Self { context, engine_object }
    }

    pub async fn get_string_field_or_throw(&self, alias: Option<String>) -> String {
        return get_strict_internal("stringField".to_owned(), todo!("translate ClassLiteralExpression at Kotlin line 147"), alias);
    }
}

pub struct MissingDefaultGetterObjectV2_Builder {
    pub context: ExecutionContext,
}

impl MissingDefaultGetterObjectV2_Builder {
    pub fn new(context: ExecutionContext) -> Self {
        Self { context }
    }

    pub fn string_field(&self, string_field: String) -> Builder {
        put("stringField".to_owned(), string_field);
        return self;
    }

    pub fn build(&self) -> Inferred { MissingDefaultGetterObjectV2::new(context, build_engine_object_data()) }
}

// Kotlin line 165
pub struct MissingNonDefaultGetterObjectV2 {
    pub context: InternalContext,
    pub engine_object: EngineObject,
}

impl MissingNonDefaultGetterObjectV2 {
    pub fn new(context: InternalContext, engine_object: EngineObject) -> Self {
        Self { context, engine_object }
    }

    pub async fn get_string_field_or_throw(&self) -> String {
        return get_string_field_or_throw();
    }
}

pub struct MissingNonDefaultGetterObjectV2_Builder {
    pub context: ExecutionContext,
}

impl MissingNonDefaultGetterObjectV2_Builder {
    pub fn new(context: ExecutionContext) -> Self {
        Self { context }
    }

    pub fn string_field(&self, string_field: String) -> Builder {
        put("stringField".to_owned(), string_field);
        return self;
    }

    pub fn build(&self) -> Inferred { MissingNonDefaultGetterObjectV2::new(context, build_engine_object_data()) }
}

// Kotlin line 188
pub struct MissingSetterObjectV2 {
    pub context: InternalContext,
    pub engine_object: EngineObject,
}

impl MissingSetterObjectV2 {
    pub fn new(context: InternalContext, engine_object: EngineObject) -> Self {
        Self { context, engine_object }
    }

    pub async fn get_string_field_or_throw(&self, alias: Option<String>) -> String {
        return get_strict_internal("stringField".to_owned(), todo!("translate ClassLiteralExpression at Kotlin line 193"), alias);
    }

    pub async fn get_string_field_or_throw(&self) -> String {
        return get_string_field_or_throw(None);
    }
}

pub struct MissingSetterObjectV2_Builder {
    pub context: ExecutionContext,
}

impl MissingSetterObjectV2_Builder {
    pub fn new(context: ExecutionContext) -> Self {
        Self { context }
    }

    pub fn build(&self) -> Inferred { MissingSetterObjectV2::new(context, build_engine_object_data()) }
}

// Kotlin line 210
pub struct InputV2 {
    pub context: InternalContext,
    pub input_data: HashMap<String, Option<KotlinAny>>,
    pub graph_ql_input_object_type: GraphQLInputObjectType,
    pub string_field: String,
    pub int_field: Option<i32>,
    pub list_field: Option<Vec<Option<String>>>,
    pub nested_field: Option<Vec<Option<Vec<Option<String>>>>>,
}

impl InputV2 {
    pub fn new(context: InternalContext, input_data: HashMap<String, Option<KotlinAny>>, graph_ql_input_object_type: GraphQLInputObjectType) -> Self {
        Self { context, input_data, graph_ql_input_object_type, string_field: todo!("derive property at Kotlin line 215"), int_field: todo!("derive property at Kotlin line 216"), list_field: todo!("derive property at Kotlin line 217"), nested_field: todo!("derive property at Kotlin line 218") }
    }

    pub fn to_builder(&self) -> Builder {
        return Builder::new(self.context, self.graph_ql_input_object_type, self.input_data);
    }
}

pub struct InputV2_of {

}

impl InputV2_of {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn invoke(&self, context: ExecutionContext, block: Inferred) -> InputV2 { Builder::new(context)::apply(block)::build() }
}

pub struct InputV2_Builder {
    pub context: InternalContext,
    pub graph_ql_input_object_type: GraphQLInputObjectType,
    pub input_data: HashMap<String, Option<KotlinAny>>,
    pub input_data: HashMap<String, Option<KotlinAny>>,
}

impl InputV2_Builder {
    pub fn new(context: InternalContext, graph_ql_input_object_type: GraphQLInputObjectType, input_data: HashMap<String, Option<KotlinAny>>) -> Self {
        Self { context, graph_ql_input_object_type, input_data, input_data: LinkedHashMap::new(input_data) }
    }

    pub fn string_field(&self, value: String) -> Builder {
        self.input_data["stringField".to_owned()] = value;
        return self;
    }

    pub fn int_field(&self, value: Option<i32>) -> Builder {
        self.input_data["intField".to_owned()] = value;
        return self;
    }

    pub fn list_field(&self, value: Option<Vec<Option<String>>>) -> Builder {
        self.input_data["listField".to_owned()] = value;
        return self;
    }

    pub fn nested_field(&self, value: Option<Vec<Option<Vec<Option<String>>>>>) -> Builder {
        self.input_data["nestedField".to_owned()] = value;
        return self;
    }

    pub fn build(&self) -> InputV2 {
        validate_input_data_and_throw_as_tenant_error();
        return InputV2::new(self.context, self.input_data, self.graph_ql_input_object_type);
    }
}

pub struct InputV2_Reflection {
    pub name: String,
    pub kcls: KClass<InputV2>,
}

impl InputV2_Reflection {
    pub fn new() -> Self {
        Self { name: "InputV2".to_owned(), kcls: todo!("translate ClassLiteralExpression at Kotlin line 272") }
    }
}

pub struct InputV2_Fields {
    pub typename: Inferred,
    pub string_field: Inferred,
    pub int_field: Inferred,
    pub list_field: Inferred,
    pub nested_field: Inferred,
}

impl InputV2_Fields {
    pub fn new() -> Self {
        Self { typename: FieldImpl::new("__typename".to_owned(), Reflection), string_field: FieldImpl::new("stringField".to_owned(), Reflection), int_field: FieldImpl::new("intField".to_owned(), Reflection), list_field: FieldImpl::new("listField".to_owned(), Reflection), nested_field: FieldImpl::new("nestedField".to_owned(), Reflection) }
    }
}

// Kotlin line 284
pub struct MissingBuilderInputV2 {
    pub context: InternalContext,
    pub input_data: HashMap<String, Option<KotlinAny>>,
    pub graph_ql_input_object_type: GraphQLInputObjectType,
    pub string_field: Option<String>,
}

impl MissingBuilderInputV2 {
    pub fn new(context: InternalContext, input_data: HashMap<String, Option<KotlinAny>>, graph_ql_input_object_type: GraphQLInputObjectType) -> Self {
        Self { context, input_data, graph_ql_input_object_type, string_field: todo!("derive property at Kotlin line 289") }
    }
}

// Kotlin line 292
pub struct MissingBuilderBuildInputV2 {
    pub context: InternalContext,
    pub input_data: HashMap<String, Option<KotlinAny>>,
    pub graph_ql_input_object_type: GraphQLInputObjectType,
    pub string_field: Option<String>,
}

impl MissingBuilderBuildInputV2 {
    pub fn new(context: InternalContext, input_data: HashMap<String, Option<KotlinAny>>, graph_ql_input_object_type: GraphQLInputObjectType) -> Self {
        Self { context, input_data, graph_ql_input_object_type, string_field: todo!("derive property at Kotlin line 297") }
    }

    pub fn to_builder(&self) -> Builder {
        return Builder::new(self.context, self.graph_ql_input_object_type, self.input_data);
    }
}

pub struct MissingBuilderBuildInputV2_Builder {
    pub context: InternalContext,
    pub graph_ql_input_object_type: GraphQLInputObjectType,
    pub input_data: HashMap<String, Option<KotlinAny>>,
    pub input_data: HashMap<String, Option<KotlinAny>>,
}

impl MissingBuilderBuildInputV2_Builder {
    pub fn new(context: InternalContext, graph_ql_input_object_type: GraphQLInputObjectType, input_data: HashMap<String, Option<KotlinAny>>) -> Self {
        Self { context, graph_ql_input_object_type, input_data, input_data: LinkedHashMap::new(input_data) }
    }

    pub fn string_field(&self, value: Option<String>) -> Builder {
        self.input_data["stringField".to_owned()] = value;
        return self;
    }
}

// Kotlin line 323
pub struct MissingBuilderSetterInputV2 {
    pub context: InternalContext,
    pub input_data: HashMap<String, Option<KotlinAny>>,
    pub graph_ql_input_object_type: GraphQLInputObjectType,
    pub string_field: Option<String>,
}

impl MissingBuilderSetterInputV2 {
    pub fn new(context: InternalContext, input_data: HashMap<String, Option<KotlinAny>>, graph_ql_input_object_type: GraphQLInputObjectType) -> Self {
        Self { context, input_data, graph_ql_input_object_type, string_field: todo!("derive property at Kotlin line 328") }
    }

    pub fn to_builder(&self) -> Builder {
        return Builder::new(self.context, self.graph_ql_input_object_type, self.input_data);
    }
}

pub struct MissingBuilderSetterInputV2_Builder {
    pub context: InternalContext,
    pub graph_ql_input_object_type: GraphQLInputObjectType,
    pub input_data: HashMap<String, Option<KotlinAny>>,
    pub input_data: HashMap<String, Option<KotlinAny>>,
}

impl MissingBuilderSetterInputV2_Builder {
    pub fn new(context: InternalContext, graph_ql_input_object_type: GraphQLInputObjectType, input_data: HashMap<String, Option<KotlinAny>>) -> Self {
        Self { context, graph_ql_input_object_type, input_data, input_data: LinkedHashMap::new(input_data) }
    }

    pub fn build(&self) -> MissingBuilderSetterInputV2 {
        validate_input_data_and_throw_as_tenant_error();
        return MissingBuilderSetterInputV2::new(self.context, self.input_data, self.graph_ql_input_object_type);
    }
}

// Kotlin line 354
pub struct MissingPropertyInputV2 {
    pub context: InternalContext,
    pub input_data: HashMap<String, Option<KotlinAny>>,
    pub graph_ql_input_object_type: GraphQLInputObjectType,
}

impl MissingPropertyInputV2 {
    pub fn new(context: InternalContext, input_data: HashMap<String, Option<KotlinAny>>, graph_ql_input_object_type: GraphQLInputObjectType) -> Self {
        Self { context, input_data, graph_ql_input_object_type }
    }

    pub fn to_builder(&self) -> Builder {
        return Builder::new(self.context, self.graph_ql_input_object_type, self.input_data);
    }
}

pub struct MissingPropertyInputV2_Builder {
    pub context: InternalContext,
    pub graph_ql_input_object_type: GraphQLInputObjectType,
    pub input_data: HashMap<String, Option<KotlinAny>>,
    pub input_data: HashMap<String, Option<KotlinAny>>,
}

impl MissingPropertyInputV2_Builder {
    pub fn new(context: InternalContext, graph_ql_input_object_type: GraphQLInputObjectType, input_data: HashMap<String, Option<KotlinAny>>) -> Self {
        Self { context, graph_ql_input_object_type, input_data, input_data: LinkedHashMap::new(input_data) }
    }

    pub fn string_field(&self, value: Option<String>) -> Builder {
        self.input_data["stringField".to_owned()] = value;
        return self;
    }

    pub fn build(&self) -> MissingPropertyInputV2 {
        validate_input_data_and_throw_as_tenant_error();
        return MissingPropertyInputV2::new(self.context, self.input_data, self.graph_ql_input_object_type);
    }
}

// Kotlin line 388
pub struct MissingToBuilderInputV2 {
    pub context: InternalContext,
    pub input_data: HashMap<String, Option<KotlinAny>>,
    pub graph_ql_input_object_type: GraphQLInputObjectType,
    pub string_field: Option<String>,
}

impl MissingToBuilderInputV2 {
    pub fn new(context: InternalContext, input_data: HashMap<String, Option<KotlinAny>>, graph_ql_input_object_type: GraphQLInputObjectType) -> Self {
        Self { context, input_data, graph_ql_input_object_type, string_field: todo!("derive property at Kotlin line 393") }
    }
}

pub struct MissingToBuilderInputV2_Builder {
    pub context: InternalContext,
    pub graph_ql_input_object_type: GraphQLInputObjectType,
    pub input_data: HashMap<String, Option<KotlinAny>>,
}

impl MissingToBuilderInputV2_Builder {
    pub fn new(context: InternalContext, graph_ql_input_object_type: GraphQLInputObjectType) -> Self {
        Self { context, graph_ql_input_object_type, input_data: HashMap::new() }
    }

    pub fn string_field(&self, value: Option<String>) -> Builder {
        self.input_data["stringField".to_owned()] = value;
        return self;
    }

    pub fn build(&self) -> MissingToBuilderInputV2 {
        validate_input_data_and_throw_as_tenant_error();
        return MissingToBuilderInputV2::new(self.context, self.input_data, self.graph_ql_input_object_type);
    }
}

// Kotlin line 419
pub struct MissingGetterImplInputV2 {
    pub context: InternalContext,
    pub input_data: HashMap<String, Option<KotlinAny>>,
    pub graph_ql_input_object_type: GraphQLInputObjectType,
    pub enum_field: Option<ExerciserTestEnum>,
}

impl MissingGetterImplInputV2 {
    pub fn new(context: InternalContext, input_data: HashMap<String, Option<KotlinAny>>, graph_ql_input_object_type: GraphQLInputObjectType) -> Self {
        Self { context, input_data, graph_ql_input_object_type, enum_field: None }
    }

    pub fn to_builder(&self) -> Builder {
        return Builder::new(self.context, self.graph_ql_input_object_type, self.input_data);
    }
}

pub struct MissingGetterImplInputV2_Builder {
    pub context: InternalContext,
    pub graph_ql_input_object_type: GraphQLInputObjectType,
    pub input_data: HashMap<String, Option<KotlinAny>>,
    pub input_data: HashMap<String, Option<KotlinAny>>,
}

impl MissingGetterImplInputV2_Builder {
    pub fn new(context: InternalContext, graph_ql_input_object_type: GraphQLInputObjectType, input_data: HashMap<String, Option<KotlinAny>>) -> Self {
        Self { context, graph_ql_input_object_type, input_data, input_data: mutable_map_of(todo!("translate BinaryExpression at Kotlin line 441")) }
    }

    pub fn enum_field(&self, value: Option<ExerciserTestEnum>) -> Builder {
        self.input_data["enumField".to_owned()] = value;
        return self;
    }

    pub fn build(&self) -> MissingGetterImplInputV2 {
        validate_input_data_and_throw_as_tenant_error();
        return MissingGetterImplInputV2::new(self.context, self.input_data, self.graph_ql_input_object_type);
    }
}

// Kotlin line 456
pub struct MissingBuilderConstructorInputV2 {
    pub context: InternalContext,
    pub input_data: HashMap<String, Option<KotlinAny>>,
    pub graph_ql_input_object_type: GraphQLInputObjectType,
    pub string_field: String,
}

impl MissingBuilderConstructorInputV2 {
    pub fn new(context: InternalContext, input_data: HashMap<String, Option<KotlinAny>>, graph_ql_input_object_type: GraphQLInputObjectType) -> Self {
        Self { context, input_data, graph_ql_input_object_type, string_field: todo!("derive property at Kotlin line 461") }
    }

    pub fn to_builder(&self) -> Builder {
        return Builder::new(self.context, self.graph_ql_input_object_type, self.input_data);
    }
}

pub struct MissingBuilderConstructorInputV2_Builder {
    pub context: InternalContext,
    pub graph_ql_input_object_type: GraphQLInputObjectType,
    pub input_data: HashMap<String, Option<KotlinAny>>,
    pub input_data: HashMap<String, Option<KotlinAny>>,
}

impl MissingBuilderConstructorInputV2_Builder {
    pub fn new(context: InternalContext, graph_ql_input_object_type: GraphQLInputObjectType, input_data: HashMap<String, Option<KotlinAny>>) -> Self {
        Self { context, graph_ql_input_object_type, input_data, input_data: LinkedHashMap::new(input_data) }
    }

    pub fn string_field(&self, value: String) -> Builder {
        self.input_data["stringField".to_owned()] = value;
        return self;
    }

    pub fn build(&self) -> MissingBuilderConstructorInputV2 {
        validate_input_data_and_throw_as_tenant_error();
        return MissingBuilderConstructorInputV2::new(self.context, self.input_data, self.graph_ql_input_object_type);
    }
}

// Kotlin line 486
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExerciserTestEnum {
    A,
    B,
    C
}

pub struct ExerciserTestEnum_Reflection {
    pub kcls: Inferred,
    pub name: String,
}

impl ExerciserTestEnum_Reflection {
    pub fn new() -> Self {
        Self { kcls: todo!("translate ClassLiteralExpression at Kotlin line 492"), name: "ExerciserTestEnum".to_owned() }
    }
}

// Kotlin line 497
pub struct TestArgObject {
    pub context: InternalContext,
    pub engine_object: EngineObject,
}

impl TestArgObject {
    pub fn new(context: InternalContext, engine_object: EngineObject) -> Self {
        Self { context, engine_object }
    }

    pub async fn get_test_or_throw(&self, alias: Option<String>) -> String {
        return get_strict_internal("test".to_owned(), todo!("translate ClassLiteralExpression at Kotlin line 502"), alias);
    }

    pub async fn get_test_or_throw(&self) -> String {
        return get_test_or_throw(None);
    }
}

pub struct TestArgObject_Builder {
    pub context: ExecutionContext,
}

impl TestArgObject_Builder {
    pub fn new(context: ExecutionContext) -> Self {
        Self { context }
    }

    pub fn test(&self, test: String) -> Builder {
        put("test".to_owned(), test);
        return self;
    }

    pub fn build(&self) -> Inferred { TestArgObject::new(context, build_engine_object_data()) }
}

// Kotlin line 524
pub struct TestArgObject_Test_Arguments {
    pub context: InternalContext,
    pub input_data: HashMap<String, Option<KotlinAny>>,
    pub graph_ql_input_object_type: GraphQLInputObjectType,
    pub input: Option<InputV2>,
    pub enum_: ExerciserTestEnum,
}

impl TestArgObject_Test_Arguments {
    pub fn new(context: InternalContext, input_data: HashMap<String, Option<KotlinAny>>, graph_ql_input_object_type: GraphQLInputObjectType) -> Self {
        Self { context, input_data, graph_ql_input_object_type, input: todo!("derive property at Kotlin line 529"), enum_: todo!("derive property at Kotlin line 530") }
    }

    pub fn to_builder(&self) -> Builder {
        return Builder::new(self.context, self.graph_ql_input_object_type, self.input_data);
    }
}

pub struct TestArgObject_Test_Arguments_Builder {
    pub context: InternalContext,
    pub graph_ql_input_object_type: GraphQLInputObjectType,
    pub input_data: HashMap<String, Option<KotlinAny>>,
    pub input_data: HashMap<String, Option<KotlinAny>>,
}

impl TestArgObject_Test_Arguments_Builder {
    pub fn new(context: InternalContext, graph_ql_input_object_type: GraphQLInputObjectType, input_data: HashMap<String, Option<KotlinAny>>) -> Self {
        Self { context, graph_ql_input_object_type, input_data, input_data: LinkedHashMap::new(input_data) }
    }

    pub fn input(&self, value: Option<InputV2>) -> Builder {
        put("input".to_owned(), value);
        return self;
    }

    pub fn enum_(&self, value: ExerciserTestEnum) -> Builder {
        put("enum".to_owned(), value);
        return self;
    }

    pub fn build(&self) -> TestArgObject_Test_Arguments {
        validate_input_data_and_throw_as_tenant_error();
        return TestArgObject_Test_Arguments::new(self.context, self.input_data, self.graph_ql_input_object_type);
    }
}

// Kotlin line 566
pub struct Under_Score_Object {
    pub context: InternalContext,
    pub engine_object: EngineObject,
}

impl Under_Score_Object {
    pub fn new(context: InternalContext, engine_object: EngineObject) -> Self {
        Self { context, engine_object }
    }

    pub async fn get_some_field_or_throw(&self, alias: Option<String>) -> String {
        return get_strict_internal("someField".to_owned(), todo!("translate ClassLiteralExpression at Kotlin line 572"), alias);
    }
}

pub struct Under_Score_Object_Builder {
    pub context: ExecutionContext,
}

impl Under_Score_Object_Builder {
    pub fn new(context: ExecutionContext) -> Self {
        Self { context }
    }

    pub fn some_field(&self, some_field: String) -> Builder {
        put("someField".to_owned(), some_field);
        return self;
    }

    pub fn build(&self) -> Inferred { Under_Score_Object::new(context, build_engine_object_data()) }
}

// Kotlin line 590
pub struct Under_Score_Object_SomeField_Arguments {
    pub context: InternalContext,
    pub input_data: HashMap<String, Option<KotlinAny>>,
    pub graph_ql_input_object_type: GraphQLInputObjectType,
    pub string_arg: String,
    pub int_arg: Option<i32>,
}

impl Under_Score_Object_SomeField_Arguments {
    pub fn new(context: InternalContext, input_data: HashMap<String, Option<KotlinAny>>, graph_ql_input_object_type: GraphQLInputObjectType) -> Self {
        Self { context, input_data, graph_ql_input_object_type, string_arg: todo!("derive property at Kotlin line 596"), int_arg: todo!("derive property at Kotlin line 597") }
    }

    pub fn to_builder(&self) -> Builder {
        return Builder::new(self.context, self.graph_ql_input_object_type, self.input_data);
    }
}

pub struct Under_Score_Object_SomeField_Arguments_Builder {
    pub context: InternalContext,
    pub graph_ql_input_object_type: GraphQLInputObjectType,
    pub input_data: HashMap<String, Option<KotlinAny>>,
    pub input_data: HashMap<String, Option<KotlinAny>>,
}

impl Under_Score_Object_SomeField_Arguments_Builder {
    pub fn new(context: InternalContext, graph_ql_input_object_type: GraphQLInputObjectType, input_data: HashMap<String, Option<KotlinAny>>) -> Self {
        Self { context, graph_ql_input_object_type, input_data, input_data: LinkedHashMap::new(input_data) }
    }

    pub fn string_arg(&self, value: String) -> Builder {
        put("stringArg".to_owned(), value);
        return self;
    }

    pub fn int_arg(&self, value: Option<i32>) -> Builder {
        put("intArg".to_owned(), value);
        return self;
    }

    pub fn build(&self) -> Under_Score_Object_SomeField_Arguments {
        validate_input_data_and_throw_as_tenant_error();
        return Under_Score_Object_SomeField_Arguments::new(self.context, self.input_data, self.graph_ql_input_object_type);
    }
}
