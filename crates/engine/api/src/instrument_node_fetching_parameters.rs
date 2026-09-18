// Draft only. Source core/engine/api/src/main/kotlin/viaduct/engine/api/instrumentation/InstrumentNodeFetchingParameters.kt
use std::collections::{HashMap, HashSet};
use crate::execution_attribution::ExecutionAttribution;
use crate::resolver_metadata::ResolverMetadata;

// Kotlin line 6
pub struct InstrumentNodeFetchingParameters {
    pub required_by: Option<ExecutionAttribution>,
    pub resolver_metadata: Option<ResolverMetadata>,
}

impl InstrumentNodeFetchingParameters {
    pub fn new(required_by: Option<ExecutionAttribution>, resolver_metadata: Option<ResolverMetadata>) -> Self {
        Self { required_by, resolver_metadata }
    }
}
