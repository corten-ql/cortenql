// Draft only. Source core/engine/runtime/src/main/kotlin/viaduct/engine/runtime/FetchedValueWithExtensions.kt
use std::collections::{HashMap, HashSet};
use crate::composite_local_context::CompositeLocalContext;

// Kotlin line 7
pub struct FetchedValueWithExtensions {
    pub fetched_value: Option<KotlinAny>,
    pub errors: Vec<GraphQLError>,
    pub local_context: CompositeLocalContext,
    pub extensions: HashMap<KotlinAny, Option<KotlinAny>>,
}

impl FetchedValueWithExtensions {
    pub fn new(fetched_value: Option<KotlinAny>, errors: Vec<GraphQLError>, local_context: CompositeLocalContext, extensions: HashMap<KotlinAny, Option<KotlinAny>>) -> Self {
        Self { fetched_value, errors, local_context, extensions }
    }
}
