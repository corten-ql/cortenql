// Draft only. Source core/engine/api/src/main/kotlin/viaduct/engine/api/spi/NodeResolverExecutor.kt
use std::collections::{HashMap, HashSet};
use crate::engine_execution_context::EngineExecutionContext;
use crate::engine_object_data::EngineObjectData;
use crate::engine_selection_set::EngineSelectionSet;
use crate::resolver_metadata::ResolverMetadata;
use crate::resolver_instrumentation_context::ResolverInstrumentationContext;

// Kotlin line 9
pub trait NodeResolverExecutor {
    fn type_name(&self) -> String;
    fn metadata(&self) -> ResolverMetadata;
    fn is_batching(&self) -> bool;
    fn is_selective(&self) -> bool;
    async fn resolve(&self, selectors: Vec<Selector>, context: EngineExecutionContext, instrumentation_context: Option<ResolverInstrumentationContext>) -> HashMap<Selector, Result<EngineObjectData>>;
}

#[derive(Debug, Clone, PartialEq)]
pub struct NodeResolverExecutor_Selector {
    pub id: String,
    pub selections: EngineSelectionSet,
}

impl NodeResolverExecutor_Selector {
    pub fn new(id: String, selections: EngineSelectionSet) -> Self {
        Self { id, selections }
    }

    pub fn hash_code(&self) -> i32 { self.id.hash_code() }
}
