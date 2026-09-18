// Draft only. Source core/tenant/api/src/main/kotlin/viaduct/api/types/ConnectionArguments.kt
use std::collections::{HashMap, HashSet};
use vd_shared_apiannotations::experimental_api::ExperimentalApi;
use vd_shared_apiannotations::stable_api::StableApi;

// Kotlin line 6
pub trait ConnectionArguments {
    fn requires_total_count_for_offset_limit(&self) -> bool { false }
    fn to_offset_limit(&self, default_page_size: i32) -> OffsetLimit;
    fn to_offset_limit(&self, total_count: i32, default_page_size: i32) -> OffsetLimit {
        todo!("translate CallExpression at Kotlin line 63");
        return to_offset_limit(default_page_size);
    }
    fn validate(&self);
}
