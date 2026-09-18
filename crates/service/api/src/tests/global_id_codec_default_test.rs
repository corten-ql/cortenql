// Draft only. Source core/service/api/src/test/kotlin/viaduct/service/api/spi/GlobalIDCodecDefaultTest.kt
use std::collections::{HashMap, HashSet};
use crate::global_id_codec_default::GlobalIDCodecDefault;

// Kotlin line 9
pub struct GlobalIDCodecDefaultTest {

}

impl GlobalIDCodecDefaultTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn uses_the_canonical_global_id_wire_format(&self) {
        assert_eq!("VXNlcjoxMjM=".to_owned(), GlobalIDCodecDefault::serialize("User".to_owned(), "123".to_owned()));
        assert_eq!(DecodedGlobalID::new("User".to_owned(), "123".to_owned()), GlobalIDCodecDefault::deserialize("VXNlcjoxMjM=".to_owned()));
    }

    pub fn round_trips_local_i_ds_with_reserved_characters_and_unicode(&self) {
        let local_id = "room:東京 +/%?=42".to_owned();
        let global_id = GlobalIDCodecDefault::serialize("Listing".to_owned(), local_id);
        assert_eq!(DecodedGlobalID::new("Listing".to_owned(), local_id), GlobalIDCodecDefault::deserialize(global_id));
    }

    pub fn rejects_a_global_id_without_a_type_separator(&self) {
        let error = todo!("translate CallExpression at Kotlin line 30");
        assert!(todo!("translate PostfixExpression at Kotlin line 34").contains("Expected GlobalID to have format".to_owned()));
    }

    pub fn rejects_malformed_base64(&self) {
        let error = todo!("translate CallExpression at Kotlin line 39");
        assert!(todo!("translate PostfixExpression at Kotlin line 43").contains("Failed to deserialize GlobalID".to_owned()));
    }
}
