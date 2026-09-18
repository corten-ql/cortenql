// Draft only. Source core/service/api/src/main/kotlin/viaduct/service/api/spi/GlobalIDCodec.kt
use std::collections::{HashMap, HashSet};
use vd_shared_apiannotations::stable_api::StableApi;

// Kotlin line 5
pub trait GlobalIDCodec {
    fn serialize(&self, type_name: String, local_id: String) -> String;
    fn deserialize(&self, global_id: String) -> DecodedGlobalID;
}
