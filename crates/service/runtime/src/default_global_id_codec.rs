// Draft only. Source core/service/runtime/src/main/kotlin/viaduct/service/runtime/globalid/DefaultGlobalIDCodec.kt
use std::collections::{HashMap, HashSet};
use vd_service_api::decoded_global_id::DecodedGlobalID;
use vd_service_api::global_id_codec::GlobalIDCodec;
use vd_service_api::global_id_codec_default::GlobalIDCodecDefault;

// Kotlin line 7
pub struct DefaultGlobalIDCodec {

}

impl DefaultGlobalIDCodec {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn serialize(&self, type_name: String, local_id: String) -> String { GlobalIDCodecDefault::serialize(type_name, local_id) }

    pub fn deserialize(&self, global_id: String) -> DecodedGlobalID { GlobalIDCodecDefault::deserialize(global_id) }
}
