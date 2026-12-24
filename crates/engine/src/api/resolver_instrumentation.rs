//! Instrumentation of resolvers: hooks around the execution of a resolver.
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

/// Observes resolvers, for example for metrics, tracing or logs. The defaults do nothing.
pub trait CortenQLResolverInstrumentation: Send + Sync {
    /// Called once per request.
    fn create_instrumentation_state(&self) -> Arc<dyn InstrumentationState> {
        Arc::new(NoState)
    }
    /// A batch executor received its selectors. This is before it prepares the inputs for the module
    /// or splits the batch.
    fn on_batch_resolver_dispatch(
        &self,
        _metadata: &ResolverMetadata,
        _batch_size: usize,
        _state: Option<&Arc<dyn InstrumentationState>>,
    ) {
    }
    /// A batch resolver of a module is called, after grouping, deduplication and splitting.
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
