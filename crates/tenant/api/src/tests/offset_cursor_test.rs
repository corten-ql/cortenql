// Draft only. Source core/tenant/api/src/test/kotlin/viaduct/api/types/OffsetCursorTest.kt
use std::collections::{HashMap, HashSet};
use vd_shared_apiannotations::experimental_api::ExperimentalApi;

// Kotlin line 14
pub struct OffsetCursorTest {

}

impl OffsetCursorTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn from_offset_creates_cursor_with_encoded_value(&self) {
        let cursor = OffsetCursor::from_offset(42);
        assert!(cursor.value.is_not_empty());
        assert_false(cursor.value.contains("+".to_owned()));
        assert_false(cursor.value.contains("/".to_owned()));
        assert_false(cursor.value.contains("=".to_owned()));
    }

    pub fn from_offset_and_to_offset_roundtrip(&self) {
        todo!("translate ForExpression at Kotlin line 28");
    }

    pub fn from_offset_rejects_negative_offset(&self) {
        let exception = todo!("translate CallExpression at Kotlin line 37");
        assert!(todo!("translate PostfixExpression at Kotlin line 40").contains("non-negative".to_owned()));
        assert!(todo!("translate PostfixExpression at Kotlin line 41").contains("-1".to_owned()));
    }

    pub fn to_offset_decodes_valid_cursor(&self) {
        let cursor = OffsetCursor::from_offset(42);
        Assertions::assert_eq!(42, cursor.to_offset());
    }

    pub fn to_offset_throws_on_invalid_base64(&self) {
        let cursor = OffsetCursor::new("not-valid-base64!!!".to_owned());
        todo!("translate CallExpression at Kotlin line 53");
    }

    pub fn to_offset_throws_on_wrong_prefix(&self) {
        let wrong_prefix = Base64::get_url_encoder()::without_padding()::encode_to_string("wrong:idx:42".to_owned().to_byte_array());
        let cursor = OffsetCursor::new(wrong_prefix);
        todo!("translate CallExpression at Kotlin line 63");
    }

    pub fn to_offset_throws_on_wrong_marker(&self) {
        let wrong_marker = Base64::get_url_encoder()::without_padding()::encode_to_string("__viaduct:wrong:42".to_owned().to_byte_array());
        let cursor = OffsetCursor::new(wrong_marker);
        todo!("translate CallExpression at Kotlin line 73");
    }

    pub fn to_offset_throws_on_non_numeric_offset(&self) {
        let non_numeric = Base64::get_url_encoder()::without_padding()::encode_to_string("__viaduct:idx:abc".to_owned().to_byte_array());
        let cursor = OffsetCursor::new(non_numeric);
        todo!("translate CallExpression at Kotlin line 83");
    }

    pub fn to_offset_throws_on_negative_offset_in_cursor(&self) {
        let negative_offset = Base64::get_url_encoder()::without_padding()::encode_to_string("__viaduct:idx:-5".to_owned().to_byte_array());
        let cursor = OffsetCursor::new(negative_offset);
        todo!("translate CallExpression at Kotlin line 93");
    }

    pub fn is_valid_returns_true_for_valid_cursor(&self) {
        let cursor = OffsetCursor::from_offset(100);
        assert!(OffsetCursor::is_valid(cursor.value));
    }

    pub fn is_valid_returns_false_for_invalid_cursor(&self) {
        assert_false(OffsetCursor::is_valid("invalid".to_owned()));
        assert_false(OffsetCursor::is_valid("".to_owned()));
        let wrong_format = Base64::get_url_encoder()::without_padding()::encode_to_string("bad:format".to_owned().to_byte_array());
        assert_false(OffsetCursor::is_valid(wrong_format));
    }

    pub fn from_offset_is_deterministic_same_input_same_output(&self) {
        let cursor1 = OffsetCursor::from_offset(50);
        let cursor2 = OffsetCursor::from_offset(50);
        assert_eq!(cursor1.value, cursor2.value);
    }

    pub fn handles_large_offsets(&self) {
        let large_offset = Int::max_value - 1;
        let cursor = OffsetCursor::from_offset(large_offset);
        Assertions::assert_eq!(large_offset, cursor.to_offset());
    }

    pub fn handles_zero_offset(&self) {
        let cursor = OffsetCursor::from_offset(0);
        Assertions::assert_eq!(0, cursor.to_offset());
        let decoded = Base64::get_url_decoder()::decode(cursor.value);
        let payload = String::new(decoded, Charsets::utf_8);
        assert_eq!("__viaduct:idx:0".to_owned(), payload);
    }

    pub fn different_offsets_produce_different_cursor_values(&self) {
        let cursor0 = OffsetCursor::from_offset(0);
        let cursor1 = OffsetCursor::from_offset(1);
        let cursor100 = OffsetCursor::from_offset(100);
        assert!(cursor0.value != cursor1.value);
        assert!(cursor1.value != cursor100.value);
        assert!(cursor0.value != cursor100.value);
    }

    pub fn cursor_value_follows___viaduct_idx_format_when_decoded(&self) {
        let cursor = OffsetCursor::from_offset(42);
        let decoded = Base64::get_url_decoder()::decode(cursor.value);
        let payload = String::new(decoded, Charsets::utf_8);
        assert_eq!("__viaduct:idx:42".to_owned(), payload);
    }

    pub fn value_class_wraps_the_encoded_string_not_the_offset(&self) {
        let cursor = OffsetCursor::from_offset(42);
        assert!(cursor.value != "42".to_owned());
    }
}
