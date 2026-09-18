// Draft only. Source core/engine/runtime/src/main/kotlin/viaduct/engine/runtime/NodeResolverDispatcherImpl.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::engine_execution_context::EngineExecutionContext;
use vd_engine_api::engine_object_data::EngineObjectData;
use vd_engine_api::engine_selection_set::EngineSelectionSet;
use vd_engine_api::resolver_metadata::ResolverMetadata;
use vd_engine_api::resolver_instrumentation_context::ResolverInstrumentationContext;
use vd_engine_api::node_resolver_executor::NodeResolverExecutor;

// Kotlin line 10
pub struct NodeResolverDispatcherImpl {
    resolver: NodeResolverExecutor,
    pub is_batching: bool,
    pub resolver_metadata: ResolverMetadata,
    pub is_selective: bool,
}

impl NodeResolverDispatcherImpl {
    pub fn new(resolver: NodeResolverExecutor) -> Self {
        Self { resolver, is_batching: resolver.is_batching, resolver_metadata: resolver.metadata, is_selective: resolver.is_selective }
    }

    pub async fn resolve(&self, id: String, selections: EngineSelectionSet, context: EngineExecutionContext, instrumentation_context: Option<ResolverInstrumentationContext>) -> EngineObjectData {
        let loader = (todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 35")).node_data_loader(self.resolver);
        return loader.load_by_key(NodeResolverExecutor::Selector::new(id, selections), context, instrumentation_context).get_or_throw();
    }
}
