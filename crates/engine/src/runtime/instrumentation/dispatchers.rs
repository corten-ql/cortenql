//! Dispatchers that tell the resolver instrumentation what happens.
//!
//! Each wrapper holds a dispatcher from `resolvers` and a `CortenQLResolverInstrumentation`. For every call it
//! creates a fresh instrumentation state and lets the instrumentation wrap the call. Resolvers also get an
//! execution context that attributes what they execute to them.
use std::sync::Arc;

use cortenql_errors::throwable::Throwable;
use futures_util::future::{BoxFuture, FutureExt};

use crate::api::coordinate::Coordinate;
use crate::api::engine_execution_context::EngineExecutionContext;
use crate::api::engine_object_data::EngineObjectData;
use crate::api::engine_selection_set::EngineSelectionSet;
use crate::api::engine_value::EngineValue;
use crate::api::execution_attribution::ExecutionAttribution;
use crate::api::required_selection_set::RequiredSelectionSet;
use crate::api::resolver_instrumentation::{
    CortenQLResolverInstrumentation, InstrumentExecuteResolverParameters, ResolverInstrumentationContext,
};
use crate::api::resolver_metadata::ResolverMetadata;
use crate::api::JsonMap;
use crate::runtime::execution::context::EngineExecutionContextImpl;
use crate::runtime::execution::field_helpers::illegal_state;
use crate::runtime::resolvers::dispatcher::{EngineObjectDataFactory, FieldResolverDispatcher, NodeResolverDispatcher};

/// The resolver instrumentation of a request.
type Instrumentation = Arc<dyn CortenQLResolverInstrumentation>;

/// A context with a new state, for one call of a resolver.
fn new_context(instrumentation: &Instrumentation) -> ResolverInstrumentationContext {
    let state = instrumentation.create_instrumentation_state();
    ResolverInstrumentationContext { instrumentation: instrumentation.clone(), state }
}

/// The context for a resolver. What it executes is attributed to it.
fn resolver_context(
    context: &Arc<dyn EngineExecutionContext>,
    metadata: &ResolverMetadata,
) -> Result<EngineExecutionContextImpl, Throwable> {
    let context = EngineExecutionContextImpl::of(context)?.clone();
    let attribution = ExecutionAttribution::from_resolver(&metadata.name);
    Ok(context.with_attribution(attribution))
}

/// Wraps the call of a field resolver with `instrument_resolver_execution`.
///
/// The context that the caller passes to `resolve` is ignored: each call gets its own.
pub struct InstrumentedFieldResolverDispatcher {
    /// The dispatcher that does the work.
    pub dispatcher: Arc<dyn FieldResolverDispatcher>,
    /// The instrumentation that is told about each call.
    pub instrumentation: Instrumentation,
    /// The field of the resolver, for the parameters of the instrumentation.
    pub coordinate: Option<Coordinate>,
}
impl FieldResolverDispatcher for InstrumentedFieldResolverDispatcher {
    fn object_selection_set(&self) -> Option<&Arc<RequiredSelectionSet>> {
        self.dispatcher.object_selection_set()
    }
    fn query_selection_set(&self) -> Option<&Arc<RequiredSelectionSet>> {
        self.dispatcher.query_selection_set()
    }
    fn is_selective(&self) -> bool {
        self.dispatcher.is_selective()
    }
    fn has_required_selection_sets(&self) -> bool {
        self.dispatcher.has_required_selection_sets()
    }
    fn resolver_metadata(&self) -> &ResolverMetadata {
        self.dispatcher.resolver_metadata()
    }
    fn resolve<'a>(
        &'a self,
        arguments: JsonMap,
        object_value: Arc<dyn EngineObjectDataFactory>,
        query_value: Arc<dyn EngineObjectDataFactory>,
        selections: Option<Arc<dyn EngineSelectionSet>>,
        context: &'a Arc<dyn EngineExecutionContext>,
        _instrumentation: Option<&'a ResolverInstrumentationContext>,
    ) -> BoxFuture<'a, Result<EngineValue, Throwable>> {
        async move {
            let own = new_context(&self.instrumentation);
            let metadata = self.resolver_metadata();
            let context = resolver_context(context, metadata)?;
            let parameters = InstrumentExecuteResolverParameters {
                resolver_metadata: metadata.clone(),
                field_coordinate: self.coordinate.clone(),
                execution_path: context.field_path.clone(),
            };
            let context: Arc<dyn EngineExecutionContext> = Arc::new(context);
            let resolver =
                || self.dispatcher.resolve(arguments, object_value, query_value, selections, &context, Some(&own));
            let state = Some(&own.state);
            let resolver = self.instrumentation.instrument_resolver_execution(Box::new(resolver), &parameters, state);
            resolver().await
        }
        .boxed()
    }
}

/// Wraps the call of a node resolver with `instrument_resolver_execution`.
///
/// The instrumentation sees the node as an object value. The call fails if it returns something else.
pub struct InstrumentedNodeResolverDispatcher {
    /// The dispatcher that does the work.
    pub dispatcher: Arc<dyn NodeResolverDispatcher>,
    /// The instrumentation that is told about each call.
    pub instrumentation: Instrumentation,
}
impl NodeResolverDispatcher for InstrumentedNodeResolverDispatcher {
    fn resolver_metadata(&self) -> &ResolverMetadata {
        self.dispatcher.resolver_metadata()
    }
    fn is_selective(&self) -> bool {
        self.dispatcher.is_selective()
    }
    fn is_batching(&self) -> bool {
        self.dispatcher.is_batching()
    }
    fn resolve<'a>(
        &'a self,
        id: &'a str,
        selections: Arc<dyn EngineSelectionSet>,
        context: &'a Arc<dyn EngineExecutionContext>,
        _instrumentation: Option<&'a ResolverInstrumentationContext>,
    ) -> BoxFuture<'a, Result<Arc<dyn EngineObjectData>, Throwable>> {
        async move {
            let own = new_context(&self.instrumentation);
            let metadata = self.resolver_metadata();
            let context: Arc<dyn EngineExecutionContext> = Arc::new(resolver_context(context, metadata)?);
            let parameters = InstrumentExecuteResolverParameters {
                resolver_metadata: metadata.clone(),
                field_coordinate: None,
                execution_path: None,
            };
            let resolver = || {
                async { self.dispatcher.resolve(id, selections, &context, Some(&own)).await.map(EngineValue::Object) }
                    .boxed()
            };
            let state = Some(&own.state);
            let resolver = self.instrumentation.instrument_resolver_execution(Box::new(resolver), &parameters, state);
            match resolver().await? {
                EngineValue::Object(data) => Ok(data),
                other => Err(illegal_state(format!("Expected the instrumentation to return an object, got {other:?}"))),
            }
        }
        .boxed()
    }
}
