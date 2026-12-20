//! Combines resolver instrumentations.
//!
//! [`ChainedResolverInstrumentation`] implements `CortenQLResolverInstrumentation` over a list. Its state is the
//! list of the states of its parts. Notifications go to all parts in order, and wrapping hooks are applied so
//! that the first instrumentation is the outermost wrapper.
use std::any::Any;
use std::sync::Arc;

use crate::api::resolver_instrumentation::{
    CortenQLResolverInstrumentation, FetchSelectionInstrumentation, InstrumentExecuteResolverParameters,
    InstrumentFetchSelectionParameters, InstrumentationState, ResolverFunction, SyncFetchFunction,
};
use crate::api::resolver_metadata::ResolverMetadata;

/// Calls several instrumentations. Each has its own state, and wraps what the next ones make of a function.
pub struct ChainedResolverInstrumentation {
    /// The parts, outermost first.
    pub instrumentations: Vec<Arc<dyn CortenQLResolverInstrumentation>>,
}

/// The states, in the order of the instrumentations.
struct ChainedState(Vec<Arc<dyn InstrumentationState>>);
impl InstrumentationState for ChainedState {}

/// The state that the engine passes to a hook.
type State<'a> = Option<&'a Arc<dyn InstrumentationState>>;

impl ChainedResolverInstrumentation {
    /// Pairs each instrumentation with its own state.
    ///
    /// Panics if the state is not from `create_instrumentation_state` of this chain.
    fn with_states<'a>(
        &'a self,
        state: State<'a>,
    ) -> impl DoubleEndedIterator<Item = (&'a Arc<dyn CortenQLResolverInstrumentation>, State<'a>)> {
        let state = state.and_then(|state| (&**state as &dyn Any).downcast_ref::<ChainedState>());
        let states = &state.expect("expected the state of this chain").0;
        self.instrumentations.iter().zip(states.iter().map(Some))
    }
}

impl CortenQLResolverInstrumentation for ChainedResolverInstrumentation {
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
    /// Begins in order, and finishes in reverse order.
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
