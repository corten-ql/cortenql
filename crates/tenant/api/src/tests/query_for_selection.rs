// Draft only. Source core/tenant/api/src/testFixtures/kotlin/viaduct/api/testing/types/QueryForSelection.kt
use std::collections::{HashMap, HashSet};
use crate::query::Query;

// Kotlin line 5
pub struct QueryForSelection {
    pub selections: String,
    pub query: Query,
}

impl QueryForSelection {
    pub fn new(selections: String, query: Query) -> Self {
        Self { selections, query }
    }
}
