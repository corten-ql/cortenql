// Draft only. Source core/tenant/api/src/testFixtures/kotlin/viaduct/api/testing/types/MutationForSelection.kt
use std::collections::{HashMap, HashSet};
use crate::mutation::Mutation;

// Kotlin line 5
pub struct MutationForSelection {
    pub selections: String,
    pub mutation: Mutation,
}

impl MutationForSelection {
    pub fn new(selections: String, mutation: Mutation) -> Self {
        Self { selections, mutation }
    }
}
