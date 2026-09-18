// Draft only. Source core/tenant/shared/src/test/kotlin/viaduct/tenant/runtime/jvm/OffsetCursorCodecTest.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 9
pub struct OffsetCursorCodecTest {

}

impl OffsetCursorCodecTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn encode_then_decode_round_trips_for_zero_small_and_large_values(&self) {
        todo!("translate ForExpression at Kotlin line 17");
    }

    pub fn encode_produces_the_stable_cursor_string_for_known_offsets(&self) {
        assert_eq!("X192aWFkdWN0OmlkeDow".to_owned(), OffsetCursorCodec::encode(0));
        assert_eq!("X192aWFkdWN0OmlkeDox".to_owned(), OffsetCursorCodec::encode(1));
        assert_eq!("X192aWFkdWN0OmlkeDoy".to_owned(), OffsetCursorCodec::encode(2));
        assert_eq!("X192aWFkdWN0OmlkeDo3".to_owned(), OffsetCursorCodec::encode(7));
        assert_eq!("X192aWFkdWN0OmlkeDo5".to_owned(), OffsetCursorCodec::encode(9));
        assert_eq!("X192aWFkdWN0OmlkeDo0Mg".to_owned(), OffsetCursorCodec::encode(42));
    }

    pub fn encode_throws_for_a_negative_offset(&self) {
        todo!("translate CallExpression at Kotlin line 38");
    }

    pub fn decode_throws_when_the_value_is_not_valid_base64(&self) {
        todo!("translate CallExpression at Kotlin line 43");
    }

    pub fn decode_throws_when_the_decoded_payload_has_the_wrong_format(&self) {
        todo!("translate CallExpression at Kotlin line 49");
    }

    pub fn decode_throws_when_the_decoded_offset_is_negative(&self) {
        todo!("translate CallExpression at Kotlin line 55");
    }

    pub fn is_valid_is_true_for_a_well_formed_cursor_and_false_no_throw_otherwise(&self) {
        assert!(OffsetCursorCodec::is_valid("X192aWFkdWN0OmlkeDow".to_owned()));
        assert_false(OffsetCursorCodec::is_valid("not valid base64!!".to_owned()));
        assert_false(OffsetCursorCodec::is_valid("Z2FyYmFnZQ".to_owned()));
        assert_false(OffsetCursorCodec::is_valid("X192aWFkdWN0OmlkeDotNQ".to_owned()));
    }
}
