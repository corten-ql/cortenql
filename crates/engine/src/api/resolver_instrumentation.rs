//! Instrumentation of resolvers: hooks around the execution of a resolver.
//!
//! The hooks around operations and fields are in `runtime::instrumentation`.
use cortenql_errors::throwable::Throwable;
use futures_util::future::BoxFuture;

use crate::api::coordinate::Coordinate;
use crate::api::engine_value::EngineValue;
use crate::api::resolver_metadata::ResolverMetadata;
use crate::api::result_path::ResultPath;

/// Runs a resolver.
pub type ResolverFunction<'a> = Box<dyn FnOnce() -> BoxFuture<'a, Result<EngineValue, Throwable>> + Send + 'a>;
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
    /// Wraps the execution of a resolver.
    fn instrument_resolver_execution<'a>(
        &'a self,
        resolver: ResolverFunction<'a>,
        _parameters: &'a InstrumentExecuteResolverParameters,
    ) -> ResolverFunction<'a> {
        resolver
    }
}

/// Does nothing.
#[derive(Debug, Clone, Copy, Default)]
pub struct DefaultResolverInstrumentation;
impl CortenQLResolverInstrumentation for DefaultResolverInstrumentation {}
