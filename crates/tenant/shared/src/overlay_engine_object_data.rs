// Draft only. Source core/tenant/shared/src/main/kotlin/viaduct/tenant/runtime/jvm/OverlayEngineObjectData.kt
use std::collections::{HashMap, HashSet};
use vd_shared_apiannotations::internal_api::InternalApi;
use vd_engine_api::engine_object_data::EngineObjectData;

// Kotlin line 7
pub struct OverlayEngineObjectData {
    overlay: Sync,
    base: Sync,
    pub type_: GraphQLObjectType,
}

impl OverlayEngineObjectData {
    pub fn new(overlay: Sync, base: Sync) -> Self {
        Self { overlay, base, type_: base.type_ }
    }

    pub fn get(&self, selection: String) -> Option<KotlinAny> { if self.overlay.is_present(selection) { self.overlay.get(selection) } else { self.base.get(selection) } }

    pub fn get_or_null(&self, selection: String) -> Option<KotlinAny> { if self.overlay.is_present(selection) { self.overlay.get_or_null(selection) } else { self.base.get_or_null(selection) } }

    pub fn is_present(&self, selection: String) -> bool { self.overlay.is_present(selection) || self.base.is_present(selection) }

    pub fn get_selections(&self) -> Vec<String> { todo!("translate CallExpression at Kotlin line 30") }

    pub async fn fetch(&self, selection: String) -> Inferred { get(selection) }

    pub async fn fetch_or_null(&self, selection: String) -> Inferred { get_or_null(selection) }

    pub async fn fetch_selections(&self) -> Vec<String> { get_selections() }
}
