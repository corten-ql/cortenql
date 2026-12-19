//! Combines several data loader instrumentations into one. Only tests use it at the moment.
// Ported from core/shared/dataloader/src/main/kotlin/viaduct/dataloader/ChainedDataLoaderInstrumentation.kt
use std::any::Any;
use std::sync::Arc;

use futures_util::future::BoxFuture;

use crate::dataloader::data_loader_instrumentation::{
    BatchState, DataLoaderInstrumentation, KeyContext, OnCompleteLoad,
};

/// Calls several instrumentations, each with its own state.
pub struct ChainedDataLoaderInstrumentation(Vec<Arc<dyn DataLoaderInstrumentation>>);

/// One state per instrumentation, in the same order.
struct States(Vec<BatchState>);

/// The states of the chained instrumentations. Panics for a state that another instrumentation created.
fn states(batch_state: &BatchState) -> &[BatchState] {
    &batch_state.downcast_ref::<States>().expect("state was created by this instrumentation").0
}

impl ChainedDataLoaderInstrumentation {
    /// The instrumentations are called in this order.
    pub fn new(instrumentations: Vec<Arc<dyn DataLoaderInstrumentation>>) -> Self {
        Self(instrumentations)
    }
}

impl DataLoaderInstrumentation for ChainedDataLoaderInstrumentation {
    fn on_batch_resolver_dispatch(&self, resolver_type: &str, batch_size: usize) {
        self.0.iter().for_each(|i| i.on_batch_resolver_dispatch(resolver_type, batch_size));
    }

    fn on_batch_resolver_invocation(&self, resolver_type: &str, batch_size: usize) {
        self.0.iter().for_each(|i| i.on_batch_resolver_invocation(resolver_type, batch_size));
    }

    fn create_batch_state(&self) -> BatchState {
        Arc::new(States(self.0.iter().map(|i| i.create_batch_state()).collect()))
    }

    fn begin_load(
        &self,
        key: &(dyn Any + Send + Sync),
        key_context: Option<&KeyContext>,
        batch_state: &BatchState,
    ) -> OnCompleteLoad {
        let pairs = self.0.iter().zip(states(batch_state));
        let delegates: Vec<_> = pairs.map(|(i, s)| i.begin_load(key, key_context, s)).collect();
        Box::new(move |result, batch_state| {
            for (delegate, state) in delegates.into_iter().zip(states(batch_state)) {
                delegate(result, state);
            }
        })
    }

    fn on_add_batch_entry(
        &self,
        key: &(dyn Any + Send + Sync),
        key_context: Option<&KeyContext>,
        batch_state: &BatchState,
    ) {
        for (i, state) in self.0.iter().zip(states(batch_state)) {
            i.on_add_batch_entry(key, key_context, state);
        }
    }

    /// The last instrumentation is the outermost.
    fn instrument_batch_load<'a>(&'a self, load: BoxFuture<'a, ()>, batch_state: &'a BatchState) -> BoxFuture<'a, ()> {
        let pairs = self.0.iter().zip(states(batch_state));
        pairs.fold(load, |load, (i, state)| i.instrument_batch_load(load, state))
    }
}
