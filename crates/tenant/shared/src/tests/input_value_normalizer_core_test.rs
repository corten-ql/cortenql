// Draft only. Source core/tenant/shared/src/test/kotlin/viaduct/tenant/runtime/jvm/InputValueNormalizerCoreTest.kt
use std::collections::{HashMap, HashSet};
use vd_shared_errors::exceptions::TenantUsageException;
use vd_service_api::decoded_global_id::DecodedGlobalID;
use vd_service_api::global_id_codec::GlobalIDCodec;

// Kotlin line 14
pub struct InputValueNormalizerCoreTest {
    recurse_false_adapter: Inferred,
    recurse_true_adapter: Inferred,
}

impl InputValueNormalizerCoreTest {
    pub fn new() -> Self {
        Self { recurse_false_adapter: FakeAdapter::new(false), recurse_true_adapter: FakeAdapter::new(true) }
    }

    pub fn null_value_passes_through_as_null(&self) {
        let codec = RecordingGlobalIDCodec::new();
        let result = InputValueNormalizerCore::normalize_value_for_engine(None, codec, self.recurse_false_adapter);
        assert_null(result);
        assert!(codec.serialize_calls.is_empty(), "codec should not be touched for null".to_owned());
    }

    pub fn global_id_value_is_serialized_via_the_codec(&self) {
        let codec = RecordingGlobalIDCodec::new();
        let result = InputValueNormalizerCore::normalize_value_for_engine(FakeGlobalId::new("User".to_owned(), "42".to_owned()), codec, self.recurse_false_adapter);
        assert_eq!("User:42".to_owned(), result);
        assert_eq!(vec![todo!("translate BinaryExpression at Kotlin line 85")], codec.serialize_calls);
    }

    pub fn input_wrapper_with_recurse_into_input_data_false_returns_input_data_unchanged_without_recursing(&self) {
        let codec = RecordingGlobalIDCodec::new();
        let input_data = map_of(todo!("translate BinaryExpression at Kotlin line 93"), todo!("translate BinaryExpression at Kotlin line 93"));
        let result = InputValueNormalizerCore::normalize_value_for_engine(FakeInput::new(input_data), codec, self.recurse_false_adapter);
        assert_same(input_data, result, "the backing inputData map should be returned as-is".to_owned());
        assert!(codec.serialize_calls.is_empty(), "no recursion means the nested GlobalID is never serialized".to_owned());
    }

    pub fn input_wrapper_with_recurse_into_input_data_true_serializes_nested_global_id_inside_input_data(&self) {
        let codec = RecordingGlobalIDCodec::new();
        let input_data = map_of(todo!("translate BinaryExpression at Kotlin line 108"), todo!("translate BinaryExpression at Kotlin line 108"));
        let result = InputValueNormalizerCore::normalize_value_for_engine(FakeInput::new(input_data), codec, self.recurse_true_adapter);
        assert_eq!(map_of(todo!("translate BinaryExpression at Kotlin line 116"), todo!("translate BinaryExpression at Kotlin line 116")), result);
        assert_eq!(vec![todo!("translate BinaryExpression at Kotlin line 117")], codec.serialize_calls);
    }

    pub fn enum_value_is_normalized_to_its_name(&self) {
        let codec = RecordingGlobalIDCodec::new();
        let result = InputValueNormalizerCore::normalize_value_for_engine(Color::green, codec, self.recurse_false_adapter);
        assert_eq!("GREEN".to_owned(), result);
    }

    pub fn nested_map_values_are_recursively_normalized(&self) {
        let codec = RecordingGlobalIDCodec::new();
        let value = map_of(todo!("translate BinaryExpression at Kotlin line 133"), todo!("translate BinaryExpression at Kotlin line 134"), todo!("translate BinaryExpression at Kotlin line 135"));
        let result = InputValueNormalizerCore::normalize_value_for_engine(value, codec, self.recurse_false_adapter);
        assert_eq!(map_of(todo!("translate BinaryExpression at Kotlin line 141"), todo!("translate BinaryExpression at Kotlin line 141"), todo!("translate BinaryExpression at Kotlin line 141")), result);
    }

    pub fn iterable_elements_are_recursively_normalized_into_a_list(&self) {
        let codec = RecordingGlobalIDCodec::new();
        let value = vec![FakeGlobalId::new("User".to_owned(), "1".to_owned()), Color::green, "plain".to_owned()];
        let result = InputValueNormalizerCore::normalize_value_for_engine(value, codec, self.recurse_false_adapter);
        assert_eq!(vec!["User:1".to_owned(), "GREEN".to_owned(), "plain".to_owned()], result);
    }

    pub fn array_elements_are_recursively_normalized_and_returned_as_a_list(&self) {
        let codec = RecordingGlobalIDCodec::new();
        let value = vec![FakeGlobalId::new("User".to_owned(), "2".to_owned()), "plain".to_owned()];
        let result = InputValueNormalizerCore::normalize_value_for_engine(value, codec, self.recurse_false_adapter);
        assert_eq!(vec!["User:2".to_owned(), "plain".to_owned()], result);
    }

    pub fn unsupported_grt_throws_tenant_usage_exception_carrying_the_adapter_message(&self) {
        let codec = RecordingGlobalIDCodec::new();
        let exception = todo!("translate CallExpression at Kotlin line 170");
        assert_eq!("Type Foo is not a supported input".to_owned(), exception.message);
    }

    pub fn plain_scalar_passes_through_unchanged(&self) {
        let codec = RecordingGlobalIDCodec::new();
        let result = InputValueNormalizerCore::normalize_value_for_engine("just a string".to_owned(), codec, self.recurse_false_adapter);
        assert_eq!("just a string".to_owned(), result);
        assert!(codec.serialize_calls.is_empty());
    }

    pub fn normalize_variables_for_engine_normalizes_every_entry(&self) {
        let codec = RecordingGlobalIDCodec::new();
        let variables = map_of(todo!("translate BinaryExpression at Kotlin line 195"), todo!("translate BinaryExpression at Kotlin line 196"), todo!("translate BinaryExpression at Kotlin line 197"));
        let result = InputValueNormalizerCore::normalize_variables_for_engine(variables, codec, self.recurse_false_adapter);
        assert_eq!(map_of(todo!("translate BinaryExpression at Kotlin line 203"), todo!("translate BinaryExpression at Kotlin line 203"), todo!("translate BinaryExpression at Kotlin line 203")), result);
    }
}

pub struct InputValueNormalizerCoreTest_RecordingGlobalIDCodec {
    pub serialize_calls: Inferred,
}

impl InputValueNormalizerCoreTest_RecordingGlobalIDCodec {
    pub fn new() -> Self {
        Self { serialize_calls: vec![] }
    }

    pub fn serialize(&self, type_name: String, local_id: String) -> String {
        self.serialize_calls.add(todo!("translate BinaryExpression at Kotlin line 27"));
        return format!("{}:{}", type_name, local_id);
    }

    pub fn deserialize(&self, global_id: String) -> DecodedGlobalID { todo!("map exception to Result at Kotlin line 31") }
}

#[derive(Debug, Clone, PartialEq)]
pub struct InputValueNormalizerCoreTest_FakeGlobalId {
    pub type_name: String,
    pub internal_id: String,
}

impl InputValueNormalizerCoreTest_FakeGlobalId {
    pub fn new(type_name: String, internal_id: String) -> Self {
        Self { type_name, internal_id }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct InputValueNormalizerCoreTest_FakeInput {
    pub input_data: HashMap<String, Option<KotlinAny>>,
}

impl InputValueNormalizerCoreTest_FakeInput {
    pub fn new(input_data: HashMap<String, Option<KotlinAny>>) -> Self {
        Self { input_data }
    }
}

pub struct InputValueNormalizerCoreTest_FakeUnsupportedGrt {
    pub message: String,
}

impl InputValueNormalizerCoreTest_FakeUnsupportedGrt {
    pub fn new(message: String) -> Self {
        Self { message }
    }
}

pub struct InputValueNormalizerCoreTest_FakeAdapter {
    pub recurse_into_input_data: bool,
}

impl InputValueNormalizerCoreTest_FakeAdapter {
    pub fn new(recurse_into_input_data: bool) -> Self {
        Self { recurse_into_input_data }
    }

    pub fn global_id_parts_or_null(&self, value: Option<KotlinAny>) -> Option<(String, String)> { todo!("translate SafeQualifiedExpression at Kotlin line 52") }

    pub fn input_data_or_null(&self, value: Option<KotlinAny>) -> Option<HashMap<String, Option<KotlinAny>>> { todo!("translate SafeQualifiedExpression at Kotlin line 54") }

    pub fn unsupported_grt_message_or_null(&self, value: Option<KotlinAny>) -> Option<String> { todo!("translate SafeQualifiedExpression at Kotlin line 56") }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InputValueNormalizerCoreTest_Color {
    RED,
    GREEN
}
