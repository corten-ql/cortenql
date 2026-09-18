// Draft only. Source core/engine/api/src/main/kotlin/viaduct/engine/api/RequiredSelectionSets.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 3
#[derive(Debug, Clone, PartialEq)]
pub struct RequiredSelectionSets {
    pub object_selections: Option<RequiredSelectionSet>,
    pub query_selections: Option<RequiredSelectionSet>,
}

impl RequiredSelectionSets {
    pub fn new(object_selections: Option<RequiredSelectionSet>, query_selections: Option<RequiredSelectionSet>) -> Self {
        Self { object_selections, query_selections }
    }
}

pub struct RequiredSelectionSets_Companion {
    empty: Inferred,
}

impl RequiredSelectionSets_Companion {
    pub fn new() -> Self {
        Self { empty: RequiredSelectionSets::new(None, None) }
    }

    pub fn empty(&self) -> RequiredSelectionSets { self.empty }
}
