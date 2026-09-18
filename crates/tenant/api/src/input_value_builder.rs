// Draft only. Source core/tenant/api/src/main/kotlin/viaduct/api/internal/InputValueBuilder.kt
use std::collections::{HashMap, HashSet};
use vd_shared_apiannotations::stable_api::StableApi;

// Kotlin line 5
pub trait InputValueBuilder<T> {
    fn build(&self) -> T;
}
