// Draft only. Source core/engine/runtime/src/main/kotlin/viaduct/engine/runtime/FieldResolutionResult.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::resolution_policy::ResolutionPolicy;
use crate::composite_local_context::CompositeLocalContext;

// Kotlin line 8
#[derive(Debug, Clone, PartialEq)]
pub struct FieldResolutionResult {
    pub engine_result: Option<KotlinAny>,
    pub errors: Vec<GraphQLError>,
    pub local_context: CompositeLocalContext,
    pub extensions: HashMap<KotlinAny, Option<KotlinAny>>,
    pub original_source: Option<KotlinAny>,
    pub resolution_policy: ResolutionPolicy,
}

impl FieldResolutionResult {
    pub fn new(engine_result: Option<KotlinAny>, errors: Vec<GraphQLError>, local_context: CompositeLocalContext, extensions: HashMap<KotlinAny, Option<KotlinAny>>, original_source: Option<KotlinAny>, resolution_policy: ResolutionPolicy) -> Self {
        Self { engine_result, errors, local_context, extensions, original_source, resolution_policy }
    }
}

pub struct FieldResolutionResult_Companion {
    as_composite_local_context: CompositeLocalContext,
}

impl FieldResolutionResult_Companion {
    pub fn new() -> Self {
        Self { as_composite_local_context: todo!("derive property at Kotlin line 23") }
    }

    pub fn from_errors(&self, errors: Vec<GraphQLError>) -> Inferred { FieldResolutionResult::new(None, errors, CompositeLocalContext::empty, HashMap::new(), None) }

    pub fn from_fetched_value(&self, engine_result: Option<KotlinAny>, fetched_value: FetchedValue, resolution_policy: ResolutionPolicy, original_source: Option<KotlinAny>) -> Inferred { FieldResolutionResult::new(engine_result, fetched_value.errors, fetched_value.local_context.as_composite_local_context, todo!("translate WhenExpression at Kotlin line 49"), original_source, resolution_policy) }
}
