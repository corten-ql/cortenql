// Draft only. Source core/tenant/api/src/main/kotlin/viaduct/api/internal/DynamicOutputValueBuilder.kt
use std::collections::{HashMap, HashSet};
use vd_shared_apiannotations::internal_api::InternalApi;

// Kotlin line 5
pub trait DynamicOutputValueBuilder<T> {
    fn put(&self, name: String, value: Option<KotlinAny>) -> DynamicOutputValueBuilder<T>;
    fn build(&self) -> T;
}
