// Draft only. Source core/tenant/api/src/testFixtures/kotlin/viaduct/api/testing/spec/base/BaseFieldSpec.kt
use std::collections::{HashMap, HashSet};
use crate::selection_set::SelectionSet;
use crate::arguments::Arguments;
use crate::query::Query;
use vd_shared_apiannotations::experimental_api::ExperimentalApi;

// Kotlin line 8
pub struct BaseFieldSpec<Q, A> {
    pub arguments: Option<A>,
    pub selections: SelectionSet<KotlinAny>,
}

impl<Q, A> BaseFieldSpec<Q, A> {
    pub fn new() -> Self {
        Self { arguments: None, selections: SelectionSet::no_selections }
    }
}
