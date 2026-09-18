// Draft only. Source core/engine/runtime/src/main/kotlin/viaduct/engine/runtime/instrumentation/resolver/InstrumentedNodeResolverDispatcher.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::engine_execution_context::EngineExecutionContext;
use vd_engine_api::engine_object_data::EngineObjectData;
use vd_engine_api::engine_selection_set::EngineSelectionSet;
use vd_engine_api::execution_attribution::ExecutionAttribution;
use vd_engine_api::viaduct_resolver_instrumentation::ResolverFunction;
use vd_engine_api::resolver_instrumentation_context::ResolverInstrumentationContext;
use vd_engine_api::viaduct_resolver_instrumentation::ViaductResolverInstrumentation;
use crate::node_resolver_dispatcher::NodeResolverDispatcher;

// Kotlin line 15
pub struct InstrumentedNodeResolverDispatcher {
    pub dispatcher: NodeResolverDispatcher,
    pub instrumentation: ViaductResolverInstrumentation,
    pub resolver_metadata: Inferred,
    pub is_selective: Inferred,
    pub is_batching: Inferred,
}

impl InstrumentedNodeResolverDispatcher {
    pub fn new(dispatcher: NodeResolverDispatcher, instrumentation: ViaductResolverInstrumentation) -> Self {
        Self { dispatcher, instrumentation, resolver_metadata: todo!("derive property at Kotlin line 25"), is_selective: todo!("derive property at Kotlin line 27"), is_batching: todo!("derive property at Kotlin line 29") }
    }

    pub async fn resolve(&self, id: String, selections: EngineSelectionSet, context: EngineExecutionContext, instrumentation_context: Option<ResolverInstrumentationContext>) -> EngineObjectData {
        let create_state_parameter = ViaductResolverInstrumentation::CreateInstrumentationStateParameters::new();
        let state = self.instrumentation.create_instrumentation_state(create_state_parameter);
        let resolver_execute_param = ViaductResolverInstrumentation::InstrumentExecuteResolverParameters::new(self.dispatcher.resolver_metadata);
        let impl_with_attribution = context.copy(FpKit::todo!("translate CallExpression at Kotlin line 45"));
        let instrumented_context = InstrumentedEngineExecutionContext::new(impl_with_attribution, self.instrumentation, state);
        let instrumented_resolver = self.instrumentation.instrument_resolver_execution(todo!("translate CallExpression at Kotlin line 52"), resolver_execute_param, state);
        return instrumented_resolver.resolve();
    }
}
