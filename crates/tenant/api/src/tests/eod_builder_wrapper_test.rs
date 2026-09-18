// Draft only. Source core/tenant/api/src/test/kotlin/viaduct/api/EODBuilderWrapperTest.kt
use std::collections::{HashMap, HashSet};
use crate::eod_builder_wrapper::EODBuilderWrapper;
use crate::tests::mocks::create_schema;
use vd_shared_errors::exceptions::TenantUsageException;
use vd_service_api::global_id_codec_default::GlobalIDCodecDefault;

// Kotlin line 12
pub struct EODBuilderWrapperTest {
    test_schema: Inferred,
    test_object_type: Inferred,
    global_id_codec: Inferred,
}

impl EODBuilderWrapperTest {
    pub fn new() -> Self {
        Self { test_schema: create_schema(todo!("translate StringTemplateExpression at Kotlin line 27").trim_indent()), test_object_type: todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 46"), global_id_codec: GlobalIDCodecDefault }
    }

    pub fn unwrap_enum_handles_java_enum_instance(&self) {
        let wrapper = EODBuilderWrapper::new(self.test_object_type, self.global_id_codec);
        wrapper.put("enumField".to_owned(), TestEnum::value_a);
        let result = wrapper.get_engine_object_data();
        assert_eq!("VALUE_A".to_owned(), result.get("enumField".to_owned()));
    }

    pub fn unwrap_enum_handles_string_value_for_schema_version_skew(&self) {
        let wrapper = EODBuilderWrapper::new(self.test_object_type, self.global_id_codec);
        wrapper.put("enumField".to_owned(), "VALUE_C".to_owned());
        let result = wrapper.get_engine_object_data();
        assert_eq!("VALUE_C".to_owned(), result.get("enumField".to_owned()));
    }

    pub fn unwrap_enum_handles_string_value_matching_compiled_enum(&self) {
        let wrapper = EODBuilderWrapper::new(self.test_object_type, self.global_id_codec);
        wrapper.put("enumField".to_owned(), "VALUE_A".to_owned());
        let result = wrapper.get_engine_object_data();
        assert_eq!("VALUE_A".to_owned(), result.get("enumField".to_owned()));
    }

    pub fn unwrap_enum_rejects_integer_value(&self) {
        let wrapper = EODBuilderWrapper::new(self.test_object_type, self.global_id_codec);
        let e = todo!("translate CallExpression at Kotlin line 87");
        assert_eq!("Got non-enum value 42 for enum type (expected Enum or String)".to_owned(), e.message);
    }

    pub fn unwrap_enum_rejects_null_for_non_null_enum_field(&self) {
        let schema_with_non_null = create_schema(todo!("translate StringTemplateExpression at Kotlin line 97").trim_indent());
        let object_type = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 112");
        let wrapper = EODBuilderWrapper::new(object_type, self.global_id_codec);
        let e = todo!("translate CallExpression at Kotlin line 115");
        assert_eq!("Got null builder value for non-null type TestEnum!".to_owned(), e.message);
    }

    pub fn unwrap_enum_handles_null_for_nullable_enum_field(&self) {
        let wrapper = EODBuilderWrapper::new(self.test_object_type, self.global_id_codec);
        wrapper.put("enumField".to_owned(), None);
        let result = wrapper.get_engine_object_data();
        assert_eq!(None, result.get("enumField".to_owned()));
    }

    pub fn unwrap_enum_rejects_boolean_value(&self) {
        let wrapper = EODBuilderWrapper::new(self.test_object_type, self.global_id_codec);
        let e = todo!("translate CallExpression at Kotlin line 136");
        assert_eq!("Got non-enum value true for enum type (expected Enum or String)".to_owned(), e.message);
    }

    pub fn unwrap_enum_rejects_list_value(&self) {
        let wrapper = EODBuilderWrapper::new(self.test_object_type, self.global_id_codec);
        let e = todo!("translate CallExpression at Kotlin line 146");
        assert_eq!("Got non-enum value [VALUE_A] for enum type (expected Enum or String)".to_owned(), e.message);
    }

    pub fn unwrap_enum_rejects_map_value(&self) {
        let wrapper = EODBuilderWrapper::new(self.test_object_type, self.global_id_codec);
        let e = todo!("translate CallExpression at Kotlin line 156");
        assert_eq!("Got non-enum value {value=VALUE_A} for enum type (expected Enum or String)".to_owned(), e.message);
    }

    pub fn unwrap_enum_handles_list_of_enum_values(&self) {
        let schema_with_list = create_schema(todo!("translate StringTemplateExpression at Kotlin line 165").trim_indent());
        let object_type = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 181");
        let wrapper = EODBuilderWrapper::new(object_type, self.global_id_codec);
        wrapper.put("enumList".to_owned(), vec![TestEnum::value_a, "VALUE_B".to_owned(), "VALUE_C".to_owned()]);
        let result = wrapper.get_engine_object_data();
        assert_eq!(vec!["VALUE_A".to_owned(), "VALUE_B".to_owned(), "VALUE_C".to_owned()], result.get("enumList".to_owned()));
    }

    pub fn unwrap_enum_handles_list_with_null_values(&self) {
        let schema_with_list = create_schema(todo!("translate StringTemplateExpression at Kotlin line 194").trim_indent());
        let object_type = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 209");
        let wrapper = EODBuilderWrapper::new(object_type, self.global_id_codec);
        wrapper.put("enumList".to_owned(), vec![TestEnum::value_a, None, "VALUE_B".to_owned()]);
        let result = wrapper.get_engine_object_data();
        assert_eq!(vec!["VALUE_A".to_owned(), None, "VALUE_B".to_owned()], result.get("enumList".to_owned()));
    }

    pub fn unwrap_enum_rejects_invalid_type_in_list(&self) {
        let schema_with_list = create_schema(todo!("translate StringTemplateExpression at Kotlin line 221").trim_indent());
        let object_type = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 236");
        let wrapper = EODBuilderWrapper::new(object_type, self.global_id_codec);
        let e = todo!("translate CallExpression at Kotlin line 239");
        assert_eq!("Got non-enum value 42 for enum type (expected Enum or String)".to_owned(), e.message);
    }

    pub fn unwrap_enum_handles_empty_string(&self) {
        let wrapper = EODBuilderWrapper::new(self.test_object_type, self.global_id_codec);
        wrapper.put("enumField".to_owned(), "".to_owned());
        let result = wrapper.get_engine_object_data();
        assert_eq!("".to_owned(), result.get("enumField".to_owned()));
    }

    pub fn put_handles_multiple_fields_including_enum(&self) {
        let wrapper = EODBuilderWrapper::new(self.test_object_type, self.global_id_codec);
        wrapper.put("enumField".to_owned(), TestEnum::value_b);
        wrapper.put("stringField".to_owned(), "test".to_owned());
        wrapper.put("intField".to_owned(), 123);
        let result = wrapper.get_engine_object_data();
        assert_eq!("VALUE_B".to_owned(), result.get("enumField".to_owned()));
        assert_eq!("test".to_owned(), result.get("stringField".to_owned()));
        assert_eq!(123, result.get("intField".to_owned()));
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EODBuilderWrapperTest_TestEnum {
    VALUE_A,
    VALUE_B
}
