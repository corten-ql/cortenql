// Draft only. Source core/engine/runtime/src/main/kotlin/viaduct/engine/runtime/instrumentation/resolver/InstrumentedEngineExecutionContext.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::engine_object_data::EngineObjectData;
use vd_engine_api::engine_selection_set::EngineSelectionSet;
use vd_engine_api::resolve_selection_set_options::ResolveSelectionSetOptions;
use vd_engine_api::resolver_instrumentation_context::ResolverInstrumentationContext;
use vd_engine_api::viaduct_resolver_instrumentation::ViaductResolverInstrumentation;
use vd_engine_api::field_resolver_executor::FieldResolverExecutor;
use vd_engine_api::node_resolver_executor::NodeResolverExecutor;
use crate::dispatcher_execution_context::DispatcherExecutionContext;
use crate::engine_execution_context_impl::EngineExecutionContextImpl;
use crate::field_loader::FieldLoader;
use crate::node_data_loader::NodeDataLoader;
use crate::internal_engine_execution_context::Runtime1EngineExecutionContext;

// Kotlin line 16
pub struct InstrumentedEngineExecutionContext {
    pub impl_: EngineExecutionContextImpl,
    resolver_instrumentation: ViaductResolverInstrumentation,
    instrumentation_state: InstrumentationState,
}

impl InstrumentedEngineExecutionContext {
    pub fn new(impl_: EngineExecutionContextImpl, resolver_instrumentation: ViaductResolverInstrumentation, instrumentation_state: InstrumentationState) -> Self {
        Self { impl_, resolver_instrumentation, instrumentation_state }
    }

    pub fn field_data_loader(&self, resolver: FieldResolverExecutor) -> FieldLoader { self.impl_.field_data_loader(resolver) }

    pub fn node_data_loader(&self, resolver: NodeResolverExecutor) -> NodeDataLoader { self.impl_.node_data_loader(resolver) }

    pub async fn resolve_selection_set(&self, selection_set: EngineSelectionSet, options: ResolveSelectionSetOptions) -> Sync { InstrumentedEngineObjectData::Sync::new(self.impl_.resolve_selection_set(selection_set, options, ResolverInstrumentationContext::new(self.resolver_instrumentation, self.instrumentation_state)), self.resolver_instrumentation, self.instrumentation_state) }
}
