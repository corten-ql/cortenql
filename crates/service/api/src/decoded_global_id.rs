// Draft only. Source core/service/api/src/main/kotlin/viaduct/service/api/spi/DecodedGlobalID.kt
use std::collections::{HashMap, HashSet};
use vd_shared_apiannotations::exclude_from_jacoco_generated_report::ExcludeFromJacocoGeneratedReport;
use vd_shared_apiannotations::stable_api::StableApi;

// Kotlin line 6
#[derive(Debug, Clone, PartialEq)]
pub struct DecodedGlobalID {
    pub type_name: String,
    pub local_id: String,
}

impl DecodedGlobalID {
    pub fn new(type_name: String, local_id: String) -> Self {
        Self { type_name, local_id }
    }
}
