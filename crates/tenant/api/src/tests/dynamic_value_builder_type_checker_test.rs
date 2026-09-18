// Draft only. Source core/tenant/api/src/test/kotlin/viaduct/api/internal/DynamicValueBuilderTypeCheckerTest.kt
use std::collections::{HashMap, HashSet};
use crate::global_id::GlobalID;
use crate::tests::execution_context_mocks::MockInternalContext;
use crate::tests::execution_context_mocks::execution_context;
use crate::tests::api_test_schema::ApiTestSchema;

// Kotlin line 16
pub struct DynamicValueBuilderTypeCheckerTest {
    graphql_schema: Inferred,
    context: Inferred,
    checker: Inferred,
    o1_type: Inferred,
    o2_type: Inferred,
    user_type: Inferred,
    test_type: Inferred,
}

impl DynamicValueBuilderTypeCheckerTest {
    pub fn new() -> Self {
        Self { graphql_schema: ApiTestSchema::schema, context: MockInternalContext::create(self.graphql_schema, "viaduct.api.testschema".to_owned()), checker: DynamicValueBuilderTypeChecker::new(self.context), o1_type: self.graphql_schema.schema.get_object_type(O1::reflection::name), o2_type: self.graphql_schema.schema.get_object_type(O2::reflection::name), user_type: self.graphql_schema.schema.get_object_type("TestUser".to_owned()), test_type: self.graphql_schema.schema.get_object_type("TestType".to_owned()) }
    }

    pub fn test_basic_type_check(&self) {
        let string_field = self.o1_type.get_field("stringField".to_owned());
        let context = DynamicValueBuilderTypeChecker::FieldContext::new(string_field, self.o1_type);
        self.checker.check_type(string_field.type_, None, context);
        self.checker.check_type(string_field.type_, "abc".to_owned(), context);
    }

    pub fn test_non_null_field(&self) {
        let int_field = self.o2_type.get_field("intField".to_owned());
        let context = DynamicValueBuilderTypeChecker::FieldContext::new(int_field, self.o2_type);
        let e = todo!("translate CallExpression at Kotlin line 37");
        assert_eq!("Got null builder value for non-null type Int! for field intField".to_owned(), e.message);
    }

    pub fn test_scalar_type(&self) {
        let date_time_field = self.o2_type.get_field("dateTimeField".to_owned());
        let context = DynamicValueBuilderTypeChecker::FieldContext::new(date_time_field, self.o2_type);
        self.checker.check_type(date_time_field.type_, None, context);
        self.checker.check_type(date_time_field.type_, Instant::now(), context);
        let e = todo!("translate CallExpression at Kotlin line 50");
        assert_eq!("Expected value of type Instant for field dateTimeField, got Int".to_owned(), e.message);
    }

    pub fn test_enum_type(&self) {
        let enum_field = self.o1_type.get_field("enumField".to_owned());
        let context = DynamicValueBuilderTypeChecker::FieldContext::new(enum_field, self.o1_type);
        self.checker.check_type(enum_field.type_, None, context);
        self.checker.check_type(enum_field.type_, E1::a, context);
        self.checker.check_type(enum_field.type_, "A".to_owned(), context);
    }

    pub fn test_nullable_list_type(&self) {
        let list_field = self.o1_type.get_field("listField".to_owned());
        let context = DynamicValueBuilderTypeChecker::FieldContext::new(list_field, self.o1_type);
        self.checker.check_type(list_field.type_, None, context);
        self.checker.check_type(list_field.type_, vec![None], context);
        self.checker.check_type(list_field.type_, vec![vec![None]], context);
        let mut e = todo!("translate CallExpression at Kotlin line 79");
        assert_eq!("Got non-list builder value 10 for list type for field listField".to_owned(), e.message);
        e = todo!("translate CallExpression at Kotlin line 83");
        assert_eq!("Got non-list builder value 10 for list type for field listField".to_owned(), e.message);
    }

    pub fn test_non_nullable_list_type(&self) {
        let list_field = self.o1_type.get_field("listFieldNonNullBaseType".to_owned());
        let o2 = O2::Builder::new(self.context.execution_context)::int_field(123)::build();
        let context = DynamicValueBuilderTypeChecker::FieldContext::new(list_field, self.o1_type);
        self.checker.check_type(list_field.type_, vec![vec![o2]], context);
        let mut e = todo!("translate CallExpression at Kotlin line 96");
        assert_eq!("Got null builder value for non-null type [O2!]! for field listFieldNonNullBaseType".to_owned(), e.message);
        e = todo!("translate CallExpression at Kotlin line 100");
        assert_eq!("Got null builder value for non-null type O2! for field listFieldNonNullBaseType".to_owned(), e.message);
    }

    pub fn test_object_type(&self) {
        let object_field = self.o1_type.get_field("objectField".to_owned());
        let o2 = O2::Builder::new(self.context.execution_context)::int_field(123)::build();
        let context = DynamicValueBuilderTypeChecker::FieldContext::new(object_field, self.o1_type);
        self.checker.check_type(object_field.type_, None, context);
        self.checker.check_type(object_field.type_, o2, context);
        let e = todo!("translate CallExpression at Kotlin line 114");
        assert_eq!("Expected O2 or ValueObjectBuilder<O2> for builder value for field objectField, got 10".to_owned(), e.message);
    }

    pub fn test_backing_data(&self) {
        let backing_data_field = self.o2_type.get_field("backingDataField".to_owned());
        let context = DynamicValueBuilderTypeChecker::FieldContext::new(backing_data_field, self.o2_type);
        self.checker.check_type(backing_data_field.type_, "abc".to_owned(), context);
        let mut e = todo!("translate CallExpression at Kotlin line 126");
        assert_eq!("Expected value of type String for field backingDataField, got Int".to_owned(), e.message);
        let backing_data_list = self.o1_type.get_field("backingDataList".to_owned());
        let context2 = DynamicValueBuilderTypeChecker::FieldContext::new(backing_data_list, self.o1_type);
        self.checker.check_type(backing_data_list.type_, vec![123], context2);
        e = todo!("translate CallExpression at Kotlin line 135");
        assert_eq!("Expected value of type Int for field backingDataList, got String".to_owned(), e.message);
        let invalid_backing_data = self.o2_type.get_field("invalidBackingData".to_owned());
        let context3 = DynamicValueBuilderTypeChecker::FieldContext::new(invalid_backing_data, self.o2_type);
        let ex = todo!("translate CallExpression at Kotlin line 142");
        assert_eq!("Backing data field invalidBackingData must have @backingData directive defined in schema. None found.".to_owned(), ex.message);
    }

    pub fn test_global_id_type(&self) {
        let id_field = self.user_type.get_field("id".to_owned());
        let global_id = GlobalID::new(TestUser::reflection, "456".to_owned());
        let context = DynamicValueBuilderTypeChecker::FieldContext::new(id_field, self.user_type);
        self.checker.check_type(id_field.type_, global_id, context);
        let e = todo!("translate CallExpression at Kotlin line 155");
        assert_eq!("Expected value of type GlobalID for field id, got Int".to_owned(), e.message);
        todo!("translate CallExpression at Kotlin line 160");
    }

    pub fn test_scalar_id_type(&self) {
        let id_field = self.test_type.get_field("id".to_owned());
        let context = DynamicValueBuilderTypeChecker::FieldContext::new(id_field, self.test_type);
        self.checker.check_type(id_field.type_, "456".to_owned(), context);
        let e = todo!("translate CallExpression at Kotlin line 172");
        assert_eq!("Expected value of type String for field id, got Int".to_owned(), e.message);
    }

    pub fn test_enum_schema_version_skew_string_value_valid_in_runtime_schema_but_not_in_compiled_enum(&self) {
        let schema_with_new_enum_value = ApiTestSchema::create_schema(todo!("translate StringTemplateExpression at Kotlin line 188").trim_indent());
        let context_with_new_enum = MockInternalContext::create(schema_with_new_enum_value, "viaduct.api.testschema".to_owned());
        let checker_with_new_enum = DynamicValueBuilderTypeChecker::new(context_with_new_enum);
        let o1_type_with_new_enum = schema_with_new_enum_value.schema.get_object_type("O1".to_owned());
        let enum_field_with_new_enum = o1_type_with_new_enum.get_field("enumField".to_owned());
        let field_context = DynamicValueBuilderTypeChecker::FieldContext::new(enum_field_with_new_enum, o1_type_with_new_enum);
        checker_with_new_enum.check_type(enum_field_with_new_enum.type_, "A".to_owned(), field_context);
        checker_with_new_enum.check_type(enum_field_with_new_enum.type_, "B".to_owned(), field_context);
        checker_with_new_enum.check_type(enum_field_with_new_enum.type_, "C".to_owned(), field_context);
        let e = todo!("translate CallExpression at Kotlin line 218");
        assert_eq!("Invalid enum value 'INVALID' for type E1 for field enumField".to_owned(), e.message);
    }
}
