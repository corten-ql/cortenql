//! Hooks around the loads and batches of a data loader.
// Ported from core/shared/dataloader/src/main/kotlin/viaduct/dataloader/DataLoaderInstrumentation.kt
//
// Upstream's generic methods would prevent dynamic dispatch, so keys and values are passed as
// `dyn Any`. `instrument_batch_load` wraps the running load instead of the load function, so
// it can observe and time a load but not replace its result.
use std::any::Any;
use std::sync::Arc;

use cortenql_errors::throwable::Throwable;
use futures_util::future::BoxFuture;

/// Caller-supplied data attached to one key.
pub type KeyContext = Arc<dyn Any + Send + Sync>;
/// State that an instrumentation keeps for one batch.
pub type BatchState = Arc<dyn Any + Send + Sync>;

/// Called with the value or the failure of one load.
pub type OnCompleteLoad = Box<dyn FnOnce(Result<Option<&(dyn Any + Send + Sync)>, &Throwable>, &BatchState) + Send>;

/// Observes the loads and batches of a data loader, for as long as the loader lives.
pub trait DataLoaderInstrumentation: Send + Sync {
    /// Called with distinct batch-resolver descriptors before grouping or deduplication.
    #[cfg(test)]
    fn on_batch_resolver_dispatch(&self, _resolver_type: &str, _batch_size: usize) {}

    /// Called when a tenant batch resolver is entered, after grouping and deduplication.
    #[cfg(test)]
    fn on_batch_resolver_invocation(&self, _resolver_type: &str, _batch_size: usize) {}

    /// Creates the state for a new batch.
    fn create_batch_state(&self) -> BatchState {
        Arc::new(())
    }

    /// Called for each individual load, whether or not it is served from the cache.
    fn begin_load(
        &self,
        _key: &(dyn Any + Send + Sync),
        _key_context: Option<&KeyContext>,
        _batch_state: &BatchState,
    ) -> OnCompleteLoad {
        Box::new(|_, _| {})
    }

    /// Called only for loads that add an entry to a batch.
    fn on_add_batch_entry(
        &self,
        _key: &(dyn Any + Send + Sync),
        _key_context: Option<&KeyContext>,
        _batch_state: &BatchState,
    ) {
    }

    /// Wraps the execution of one batch load.
    fn instrument_batch_load<'a>(&'a self, load: BoxFuture<'a, ()>, _batch_state: &'a BatchState) -> BoxFuture<'a, ()> {
        load
    }
}

/// The instrumentation that does nothing.
/// Kotlin: `DataLoaderInstrumentation.DEFAULT`.
#[derive(Debug, Clone, Copy, Default)]
pub struct DefaultInstrumentation;
impl DataLoaderInstrumentation for DefaultInstrumentation {}
