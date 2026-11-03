use std::any::Any;
use std::sync::Arc;

use vd_engine_api::resolver_metadata::ResolverMetadata;
use vd_engine_api::viaduct_resolver_instrumentation::{
    FetchSelectionInstrumentation, InstrumentExecuteResolverParameters, InstrumentFetchSelectionParameters,
    InstrumentationState, ResolverFunction, SyncFetchFunction, ViaductResolverInstrumentation,
};

/// Calls several instrumentations. Each has its own state, and wraps what the next ones make of a function.
pub struct ChainedResolverInstrumentation {
    pub instrumentations: Vec<Arc<dyn ViaductResolverInstrumentation>>,
}

/// The states, in the order of the instrumentations.
struct ChainedState(Vec<Arc<dyn InstrumentationState>>);
impl InstrumentationState for ChainedState {}

type State<'a> = Option<&'a Arc<dyn InstrumentationState>>;

impl ChainedResolverInstrumentation {
    /// Panics if the state is not from `create_instrumentation_state`.
    fn with_states<'a>(
        &'a self,
        state: State<'a>,
    ) -> impl DoubleEndedIterator<Item = (&'a Arc<dyn ViaductResolverInstrumentation>, State<'a>)> {
        let state = state.and_then(|state| (&**state as &dyn Any).downcast_ref::<ChainedState>());
        let states = &state.expect("expected the state of this chain").0;
        self.instrumentations.iter().zip(states.iter().map(Some))
    }
}

impl ViaductResolverInstrumentation for ChainedResolverInstrumentation {
    fn create_instrumentation_state(&self) -> Arc<dyn InstrumentationState> {
        let states = self.instrumentations.iter().map(|each| each.create_instrumentation_state());
        Arc::new(ChainedState(states.collect()))
    }
    fn on_batch_resolver_dispatch(&self, metadata: &ResolverMetadata, batch_size: usize, state: State<'_>) {
        for (instrumentation, state) in self.with_states(state) {
            instrumentation.on_batch_resolver_dispatch(metadata, batch_size, state);
        }
    }
    fn on_batch_resolver_invocation(&self, metadata: &ResolverMetadata, batch_size: usize, state: State<'_>) {
        for (instrumentation, state) in self.with_states(state) {
            instrumentation.on_batch_resolver_invocation(metadata, batch_size, state);
        }
    }
    fn instrument_resolver_execution<'a>(
        &'a self,
        resolver: ResolverFunction<'a>,
        parameters: &'a InstrumentExecuteResolverParameters,
        state: State<'a>,
    ) -> ResolverFunction<'a> {
        self.with_states(state).rev().fold(resolver, |next, (instrumentation, state)| {
            instrumentation.instrument_resolver_execution(next, parameters, state)
        })
    }
    fn begin_fetch_selection(
        &self,
        parameters: &InstrumentFetchSelectionParameters,
        state: State<'_>,
    ) -> FetchSelectionInstrumentation {
        let begin = self.with_states(state).map(|(each, state)| each.begin_fetch_selection(parameters, state));
        let started: Vec<_> = begin.collect();
        Box::new(move |failure| started.into_iter().rev().for_each(|finish| finish(failure)))
    }
    fn instrument_read_selection<'a>(
        &'a self,
        fetch: SyncFetchFunction<'a>,
        parameters: &'a InstrumentFetchSelectionParameters,
        state: State<'a>,
    ) -> SyncFetchFunction<'a> {
        self.with_states(state).rev().fold(fetch, |next, (instrumentation, state)| {
            instrumentation.instrument_read_selection(next, parameters, state)
        })
    }
}
