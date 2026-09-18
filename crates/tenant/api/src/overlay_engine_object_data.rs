// Draft only. Source core/tenant/api/src/main/kotlin/viaduct/api/internal/OverlayEngineObjectData.kt
use std::collections::{HashMap, HashSet};
use vd_shared_apiannotations::internal_api::InternalApi;
use vd_engine_api::engine_object_data::EngineObjectData;
use vd_tenant_shared::overlay_engine_object_data::OverlayEngineObjectData;

// Kotlin line 7
pub struct OverlayEngineObjectData {
    pub overlay: Sync,
    pub base: Sync,
}

impl OverlayEngineObjectData {
    pub fn new(overlay: Sync, base: Sync) -> Self {
        Self { overlay, base }
    }
}
