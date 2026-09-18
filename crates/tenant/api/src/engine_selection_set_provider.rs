// Draft only. Source core/tenant/api/src/main/kotlin/viaduct/api/internal/EngineSelectionSetProvider.kt
use std::collections::{HashMap, HashSet};
use vd_shared_apiannotations::internal_api::InternalApi;
use vd_engine_api::engine_selection_set::EngineSelectionSet;

// Kotlin line 6
pub trait EngineSelectionSetProvider {
    fn engine_selection_set(&self) -> EngineSelectionSet;
}
