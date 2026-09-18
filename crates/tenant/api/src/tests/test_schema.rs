// Draft only. Source core/tenant/api/src/testFixtures/kotlin/viaduct/api/testing/TestSchema.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 5
pub struct TestSchema {
    pub value: String,
}

impl TestSchema {
    pub fn new(value: String) -> Self {
        Self { value }
    }
}
