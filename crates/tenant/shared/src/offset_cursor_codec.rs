// Draft only. Source core/tenant/shared/src/main/kotlin/viaduct/tenant/runtime/jvm/OffsetCursorCodec.kt
use std::collections::{HashMap, HashSet};
use vd_shared_apiannotations::internal_api::InternalApi;

// Kotlin line 6
pub struct OffsetCursorCodec {
    cursor_prefix: String,
    offset_marker: String,
    encoder: Inferred,
    decoder: Inferred,
}

impl OffsetCursorCodec {
    pub fn new() -> Self {
        Self { cursor_prefix: "__viaduct".to_owned(), offset_marker: "idx".to_owned(), encoder: Base64::get_url_encoder()::without_padding(), decoder: Base64::get_url_decoder() }
    }

    pub fn encode(&self, offset: i32) -> String {
        todo!("translate CallExpression at Kotlin line 23");
        let payload = format!("{}:{}:{}", self.cursor_prefix, self.offset_marker, offset);
        return self.encoder.encode_to_string(payload.to_byte_array(Charsets::utf_8));
    }

    pub fn decode(&self, cursor: String) -> i32 {
        let decoded = todo!("translate TryExpression at Kotlin line 35");
        let parts = decoded.split(":".to_owned());
        todo!("translate CallExpression at Kotlin line 42");
        let offset = parts[2].to_int_or_null().unwrap_or_else(|| todo!("map exception to Result at Kotlin line 47"));
        todo!("translate CallExpression at Kotlin line 49");
        return offset;
    }

    pub fn is_valid(&self, cursor: String) -> bool { todo!("translate TryExpression at Kotlin line 56") }
}
