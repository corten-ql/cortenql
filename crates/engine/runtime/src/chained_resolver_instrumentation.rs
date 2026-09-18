// Draft only. Source core/engine/runtime/src/main/kotlin/viaduct/engine/runtime/instrumentation/resolver/ChainedResolverInstrumentation.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::resolver_metadata::ResolverMetadata;
use vd_engine_api::viaduct_resolver_instrumentation::ResolverFunction;
use vd_engine_api::viaduct_resolver_instrumentation::SyncFetchFunction;
use vd_engine_api::viaduct_resolver_instrumentation::ViaductResolverInstrumentation;

// Kotlin line 8
pub struct ChainedResolverInstrumentation {
    pub instrumentations: Vec<ViaductResolverInstrumentation>,
}

impl ChainedResolverInstrumentation {
    pub fn new(instrumentations: Vec<ViaductResolverInstrumentation>) -> Self {
        Self { instrumentations }
    }

    pub fn on_batch_resolver_dispatch(&self, metadata: ResolverMetadata, batch_size: i32, state: Option<InstrumentationState>) {
        todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 29");
        self.instrumentations.todo!("translate CallExpression at Kotlin line 30");
    }

    pub fn on_batch_resolver_invocation(&self, metadata: ResolverMetadata, batch_size: i32, state: Option<InstrumentationState>) {
        todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 40");
        self.instrumentations.todo!("translate CallExpression at Kotlin line 41");
    }

    pub fn create_instrumentation_state(&self, parameters: CreateInstrumentationStateParameters) -> InstrumentationState {
        let states = self.instrumentations.todo!("translate CallExpression at Kotlin line 56");
        return ChainedInstrumentationState::new(states.to_map());
    }

    pub fn instrument_resolver_execution<T>(&self, resolver: ResolverFunction<T>, parameters: InstrumentExecuteResolverParameters, state: Option<InstrumentationState>) -> ResolverFunction<T> {
        todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 65");
        return self.instrumentations.todo!("translate CallExpression at Kotlin line 66");
    }

    pub fn begin_fetch_selection(&self, parameters: InstrumentFetchSelectionParameters, state: Option<InstrumentationState>) -> FetchSelectionInstrumentation {
        todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 76");
        let fetch_selection_instrumentations = self.instrumentations.todo!("translate CallExpression at Kotlin line 77");
        return ViaductResolverInstrumentation::todo!("translate CallExpression at Kotlin line 81");
    }

    pub fn instrument_read_selection<T>(&self, fetch_fn: SyncFetchFunction<T>, parameters: InstrumentFetchSelectionParameters, state: Option<InstrumentationState>) -> SyncFetchFunction<T> {
        todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 91");
        return self.instrumentations.todo!("translate CallExpression at Kotlin line 92");
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct ChainedResolverInstrumentation_ChainedInstrumentationState {
    pub states: HashMap<ViaductResolverInstrumentation, InstrumentationState>,
}

impl ChainedResolverInstrumentation_ChainedInstrumentationState {
    pub fn new(states: HashMap<ViaductResolverInstrumentation, InstrumentationState>) -> Self {
        Self { states }
    }

    pub fn get_state(&self, instrumentation: ViaductResolverInstrumentation) -> Inferred { self.states[instrumentation] }
}
