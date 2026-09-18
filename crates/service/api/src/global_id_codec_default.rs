// Draft only. Source core/service/api/src/main/kotlin/viaduct/service/api/spi/globalid/GlobalIDCodecDefault.kt
use std::collections::{HashMap, HashSet};
use vd_shared_apiannotations::stable_api::StableApi;
use crate::decoded_global_id::DecodedGlobalID;
use crate::global_id_codec::GlobalIDCodec;

// Kotlin line 11
pub struct GlobalIDCodecDefault {
    enc: Inferred,
    dec: Inferred,
    escaper: Escaper,
    delim: String,
}

impl GlobalIDCodecDefault {
    pub fn new() -> Self {
        Self { enc: Base64::get_encoder(), dec: Base64::get_decoder(), escaper: todo!("derive property at Kotlin line 18"), delim: ":".to_owned() }
    }

    pub fn serialize(&self, type_name: String, local_id: String) -> String { self.enc.encode_to_string(todo!("translate StringTemplateExpression at Kotlin line 33").to_byte_array()) }

    pub fn deserialize(&self, global_id: String) -> DecodedGlobalID { todo!("translate TryExpression at Kotlin line 44") }
}
