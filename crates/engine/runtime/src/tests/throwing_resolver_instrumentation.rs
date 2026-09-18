// Draft only. Source core/engine/runtime/src/test/kotlin/viaduct/engine/runtime/instrumentation/resolver/ThrowingResolverInstrumentation.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::viaduct_resolver_instrumentation::ResolverFunction;
use vd_engine_api::viaduct_resolver_instrumentation::SyncFetchFunction;
use vd_engine_api::viaduct_resolver_instrumentation::ViaductResolverInstrumentation;

// Kotlin line 7
pub struct ThrowingResolverInstrumentation {
    exception_message: String,
    throw_on_create_state: bool,
    throw_on_instrument_execute: bool,
    throw_on_instrument_fetch: bool,
    throw_on_instrument_read_selection: bool,
}

impl ThrowingResolverInstrumentation {
    pub fn new(exception_message: String, throw_on_create_state: bool, throw_on_instrument_execute: bool, throw_on_instrument_fetch: bool, throw_on_instrument_read_selection: bool) -> Self {
        Self { exception_message, throw_on_create_state, throw_on_instrument_execute, throw_on_instrument_fetch, throw_on_instrument_read_selection }
    }

    pub fn create_instrumentation_state(&self, parameters: CreateInstrumentationStateParameters) -> InstrumentationState {
        if self.throw_on_create_state {
            todo!("map exception to Result at Kotlin line 20");
        };
        return RecordingResolverInstrumentation::RecordingInstrumentationState::new();
    }

    pub fn instrument_resolver_execution<T>(&self, resolver: ResolverFunction<T>, parameters: InstrumentExecuteResolverParameters, state: Option<InstrumentationState>) -> ResolverFunction<T> {
        if self.throw_on_instrument_execute {
            todo!("map exception to Result at Kotlin line 31");
        };
        return resolver;
    }

    pub fn begin_fetch_selection(&self, parameters: InstrumentFetchSelectionParameters, state: Option<InstrumentationState>) -> FetchSelectionInstrumentation {
        if self.throw_on_instrument_fetch {
            todo!("map exception to Result at Kotlin line 41");
        };
        return ViaductResolverInstrumentation::fetch_selection_instrumentation::noop;
    }

    pub fn instrument_read_selection<T>(&self, fetch_fn: SyncFetchFunction<T>, parameters: InstrumentFetchSelectionParameters, state: Option<InstrumentationState>) -> SyncFetchFunction<T> {
        if self.throw_on_instrument_read_selection {
            todo!("map exception to Result at Kotlin line 52");
        };
        return fetch_fn;
    }
}
