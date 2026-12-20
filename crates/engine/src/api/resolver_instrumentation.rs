//! Instrumentation of resolvers: hooks around the execution of a resolver and around reads of the
//! selections that it required.
//!
//! The hooks around operations and fields are in `runtime::instrumentation`.
use std::any::Any;
use std::sync::Arc;

use cortenql_errors::throwable::Throwable;
use futures_util::future::BoxFuture;

use crate::api::coordinate::Coordinate;
use crate::api::engine_value::EngineValue;
use crate::api::resolver_metadata::ResolverMetadata;
use crate::api::result_path::ResultPath;

/// Runs a resolver.
pub type ResolverFunction<'a> = Box<dyn FnOnce() -> BoxFuture<'a, Result<EngineValue, Throwable>> + Send + 'a>;
/// Reads a selection of an object that is already resolved.
pub type SyncFetchFunction<'a> = Box<dyn FnOnce() -> Result<EngineValue, Throwable> + 'a>;
/// Called once when the values of a selection are there, with the failure if there was one.
pub type FetchSelectionInstrumentation = Box<dyn FnOnce(Option<&Throwable>) + Send>;

/// Whatever an instrumentation wants to keep for a request.
pub trait InstrumentationState: Any + Send + Sync {}

/// The state of instrumentations that have none.
#[derive(Debug, Clone, Copy, Default)]
pub struct NoState;
impl InstrumentationState for NoState {}

/// Describes the resolver call that [`CortenQLResolverInstrumentation::instrument_resolver_execution`] wraps.
#[derive(Debug, Clone, PartialEq)]
pub struct InstrumentExecuteResolverParameters {
    /// Describes the resolver.
    pub resolver_metadata: ResolverMetadata,
    /// The field that the resolver resolves, if known. `None` for a node resolver.
    pub field_coordinate: Option<Coordinate>,
    /// Where the value goes in the response, if known. `None` for a node resolver.
    pub execution_path: Option<ResultPath>,
}

/// Describes the selection that a resolver waits for or reads.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InstrumentFetchSelectionParameters {
    /// The name of the selection: the alias, or the field name.
    pub selection: String,
    /// The type of the object that the selection is read from.
    pub parent_type_name: Option<String>,
    /// Where the value is in the response, if known.
    pub result_path: Option<ResultPath>,
}

/// Observes resolvers, for example for metrics, tracing or logs. The defaults do nothing.
pub trait CortenQLResolverInstrumentation: Send + Sync {
    /// Called once per request.
    fn create_instrumentation_state(&self) -> Arc<dyn InstrumentationState> {
        Arc::new(NoState)
    }
    /// A batch executor received its selectors. This is before it prepares the inputs for the tenant
    /// or splits the batch.
    fn on_batch_resolver_dispatch(
        &self,
        _metadata: &ResolverMetadata,
        _batch_size: usize,
        _state: Option<&Arc<dyn InstrumentationState>>,
    ) {
    }
    /// A batch resolver of a tenant is called, after grouping, deduplication and splitting.
    fn on_batch_resolver_invocation(
        &self,
        _metadata: &ResolverMetadata,
        _batch_size: usize,
        _state: Option<&Arc<dyn InstrumentationState>>,
    ) {
    }
    /// Wraps the execution of a resolver.
    fn instrument_resolver_execution<'a>(
        &'a self,
        resolver: ResolverFunction<'a>,
        _parameters: &'a InstrumentExecuteResolverParameters,
        _state: Option<&'a Arc<dyn InstrumentationState>>,
    ) -> ResolverFunction<'a> {
        resolver
    }
    /// The engine starts to wait for a selection. The returned function is called when its values
    /// are there. This does not affect how resolvers are scheduled.
    fn begin_fetch_selection(
        &self,
        _parameters: &InstrumentFetchSelectionParameters,
        _state: Option<&Arc<dyn InstrumentationState>>,
    ) -> FetchSelectionInstrumentation {
        Box::new(|_| {})
    }
    /// Wraps reading a selection of an object that is already resolved.
    fn instrument_read_selection<'a>(
        &'a self,
        fetch: SyncFetchFunction<'a>,
        _parameters: &'a InstrumentFetchSelectionParameters,
        _state: Option<&'a Arc<dyn InstrumentationState>>,
    ) -> SyncFetchFunction<'a> {
        fetch
    }
}

/// Does nothing.
#[derive(Debug, Clone, Copy, Default)]
pub struct DefaultResolverInstrumentation;
impl CortenQLResolverInstrumentation for DefaultResolverInstrumentation {}

/// Carries the instrumentation and its state through the execution of a resolver.
#[derive(Clone)]
pub struct ResolverInstrumentationContext {
    /// The instrumentation to call.
    pub instrumentation: Arc<dyn CortenQLResolverInstrumentation>,
    /// The state that the instrumentation created with `create_instrumentation_state`.
    pub state: Arc<dyn InstrumentationState>,
}
