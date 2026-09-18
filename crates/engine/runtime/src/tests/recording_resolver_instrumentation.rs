// Draft only. Source core/engine/runtime/src/test/kotlin/viaduct/engine/runtime/instrumentation/resolver/RecordingResolverInstrumentation.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::viaduct_resolver_instrumentation::ResolverFunction;
use vd_engine_api::viaduct_resolver_instrumentation::SyncFetchFunction;
use vd_engine_api::viaduct_resolver_instrumentation::ViaductResolverInstrumentation;

// Kotlin line 8
pub struct RecordingResolverInstrumentation {
    pub fetch_selection_contexts: Inferred,
    pub sync_fetch_selection_contexts: Inferred,
    pub execute_resolver_contexts: Inferred,
}

impl RecordingResolverInstrumentation {
    pub fn new() -> Self {
        Self { fetch_selection_contexts: ConcurrentLinkedQueue::new(), sync_fetch_selection_contexts: ConcurrentLinkedQueue::new(), execute_resolver_contexts: ConcurrentLinkedQueue::new() }
    }

    pub fn create_instrumentation_state(&self, parameters: CreateInstrumentationStateParameters) -> InstrumentationState {
        return RecordingInstrumentationState::new();
    }

    pub fn instrument_resolver_execution<T>(&self, resolver: ResolverFunction<T>, parameters: InstrumentExecuteResolverParameters, state: Option<InstrumentationState>) -> ResolverFunction<T> { todo!("translate CallExpression at Kotlin line 36") }

    pub fn begin_fetch_selection(&self, parameters: InstrumentFetchSelectionParameters, state: Option<InstrumentationState>) -> FetchSelectionInstrumentation { ViaductResolverInstrumentation::todo!("translate CallExpression at Kotlin line 46") }

    pub fn instrument_read_selection<T>(&self, fetch_fn: SyncFetchFunction<T>, parameters: InstrumentFetchSelectionParameters, state: Option<InstrumentationState>) -> SyncFetchFunction<T> { todo!("translate CallExpression at Kotlin line 55") }

    async fn record_execution<T>(&self, execute_fn: Box<dyn Fn() -> T>, record: Box<dyn Fn(Option<KotlinAny>, Option<KotlinError>) -> ()>) -> T {
        return todo!("translate TryExpression at Kotlin line 66");
    }

    fn record_sync_execution<T>(&self, execute_fn: Box<dyn Fn() -> T>, record: Box<dyn Fn(Option<KotlinAny>, Option<KotlinError>) -> ()>) -> T {
        return todo!("translate TryExpression at Kotlin line 80");
    }

    pub fn reset(&self) {
        self.fetch_selection_contexts.clear();
        self.sync_fetch_selection_contexts.clear();
        self.execute_resolver_contexts.clear();
    }
}

pub struct RecordingResolverInstrumentation_RecordingInstrumentationState {

}

impl RecordingResolverInstrumentation_RecordingInstrumentationState {
    pub fn new() -> Self {
        Self {  }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct RecordingResolverInstrumentation_RecordingFetchSelectionContext {
    pub parameters: InstrumentFetchSelectionParameters,
    pub result: Option<KotlinAny>,
    pub error: Option<KotlinError>,
}

impl RecordingResolverInstrumentation_RecordingFetchSelectionContext {
    pub fn new(parameters: InstrumentFetchSelectionParameters, result: Option<KotlinAny>, error: Option<KotlinError>) -> Self {
        Self { parameters, result, error }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct RecordingResolverInstrumentation_RecordingExecuteResolverContext {
    pub parameters: InstrumentExecuteResolverParameters,
    pub result: Option<KotlinAny>,
    pub error: Option<KotlinError>,
}

impl RecordingResolverInstrumentation_RecordingExecuteResolverContext {
    pub fn new(parameters: InstrumentExecuteResolverParameters, result: Option<KotlinAny>, error: Option<KotlinError>) -> Self {
        Self { parameters, result, error }
    }
}
