// Draft only. Source core/tenant/api/src/main/kotlin/viaduct/api/types/OffsetLimit.kt
use std::collections::{HashMap, HashSet};
use vd_shared_apiannotations::experimental_api::ExperimentalApi;

// Kotlin line 5
#[derive(Debug, Clone, PartialEq)]
pub struct OffsetLimit {
    pub offset: i32,
    pub limit: i32,
}

impl OffsetLimit {
    pub fn new(offset: i32, limit: i32) -> Self {
        Self { offset, limit }
    }
}
