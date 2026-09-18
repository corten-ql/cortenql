// Draft only. Source core/service/api/src/test/kotlin/viaduct/service/api/spi/globalid/GlobalIDCodecDefaultTest.kt
use std::collections::{HashMap, HashSet};
use crate::decoded_global_id::DecodedGlobalID;

// Kotlin line 10
pub struct GlobalIDCodecDefaultTest {

}

impl GlobalIDCodecDefaultTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn serialize_encodes_the_type_name_and_local_id_as_base64(&self) {
        assert_eq!(base64("User:123".to_owned()), GlobalIDCodecDefault::serialize("User".to_owned(), "123".to_owned()));
    }

    pub fn serialize_url_encodes_the_local_id(&self) {
        assert_eq!(base64("User:a%3Ab+c".to_owned()), GlobalIDCodecDefault::serialize("User".to_owned(), "a:b c".to_owned()));
    }

    pub fn deserialize_restores_a_local_id_with_reserved_characters(&self) {
        let local_id = "a:b/c d&e=f%g".to_owned();
        assert_eq!(DecodedGlobalID::new("User".to_owned(), local_id), GlobalIDCodecDefault::deserialize(GlobalIDCodecDefault::serialize("User".to_owned(), local_id)));
    }

    pub fn deserialize_rejects_a_value_that_is_not_base64(&self) {
        let error = todo!("translate CallExpression at Kotlin line 33");
        assert!(todo!("translate PostfixExpression at Kotlin line 35").starts_with("Failed to deserialize GlobalID: \"not base64!\"".to_owned()));
    }

    pub fn deserialize_rejects_a_decoded_value_without_the_type_delimiter(&self) {
        let error = todo!("translate CallExpression at Kotlin line 40");
        assert!(todo!("translate PostfixExpression at Kotlin line 42").contains("Expected GlobalID to have format '<typeName>:<localID>'".to_owned()));
    }

    fn base64(&self, value: String) -> String { Base64::get_encoder()::encode_to_string(value.to_byte_array()) }
}
