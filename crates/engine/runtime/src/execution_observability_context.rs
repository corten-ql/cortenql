// Draft only. Source core/engine/runtime/src/main/kotlin/viaduct/engine/runtime/observability/ExecutionObservabilityContext.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::execution_attribution::ExecutionAttribution;
use vd_engine_api::resolver_metadata::ResolverMetadata;

// Kotlin line 6
#[derive(Debug, Clone, PartialEq)]
pub struct ExecutionObservabilityContext {
    pub attribution: Option<ExecutionAttribution>,
    pub resolver_metadata: Option<ResolverMetadata>,
    pub is_child_plan: bool,
}

impl ExecutionObservabilityContext {
    pub fn new(attribution: Option<ExecutionAttribution>, resolver_metadata: Option<ResolverMetadata>, is_child_plan: bool) -> Self {
        Self { attribution, resolver_metadata, is_child_plan }
    }
}
