// Draft only. Source core/tenant/api/src/main/kotlin/viaduct/api/documents/FragmentFromAnnotation.kt
use std::collections::{HashMap, HashSet};
use crate::composite_output::CompositeOutput;
use vd_shared_apiannotations::experimental_api::ExperimentalApi;

// Kotlin line 6
pub struct FragmentFromAnnotation<T> {
    pub fragment_text: String,
}

impl<T> FragmentFromAnnotation<T> {
    pub fn new() -> Self {
        Self { fragment_text: todo!("derive property at Kotlin line 47") }
    }
}
