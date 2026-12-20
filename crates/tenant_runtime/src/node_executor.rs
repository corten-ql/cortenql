//! Adapts node resolvers of the tenant API to the executors that the engine calls.
use std::any::type_name;
use std::future::Future;
use std::marker::PhantomData;
use std::sync::Arc;

use cortenql_engine::api::batch_execution_context::invocation_context_for;
use cortenql_engine::api::engine_execution_context::EngineExecutionContext;
use cortenql_engine::api::engine_object_data::EngineObjectData;
use cortenql_engine::api::node_resolver_executor::{NodeResolverExecutor, NodeResults, NodeSelector};
use cortenql_engine::api::resolver_instrumentation::ResolverInstrumentationContext;
use cortenql_engine::api::resolver_metadata::{ResolverMetadata, ResolverType, TenantModuleMetadata};
use cortenql_errors::exceptions::{
    handle_tenant_errors_suspend, FrameworkException, TenantResolverException, TenantUsageException,
};
use cortenql_errors::throwable::Throwable;
use cortenql_graphql::parsed_selections::FragmentDefinitions;
use cortenql_tenant_api::object::{EngineObjectRef, Object};
use cortenql_tenant_api::resolver::{BatchNodeResolver, BatchedNode, NodeResolver, ResolverNode, UnbatchedNode};
use cortenql_tenant_api::resolver_context::{NodeContext, ResolverContext};
use cortenql_tenant_api::support::node_batch::{execute_node_batch, NodeBatchContext};
use futures_util::future::{BoxFuture, FutureExt};

use crate::field_executor::{attributed_to_resolver, single, Batched, Unbatched};

/// The resolver instrumentation of the request and its state, if there is one.
type Instrumentation<'a> = Option<&'a ResolverInstrumentationContext>;
/// The data of a node, or why it could not be resolved.
type NodeResult = Result<Arc<dyn EngineObjectData>, Throwable>;

/// How to call a node resolver: one node at a time or as a batch.
pub(crate) trait NodeInvoker<T: ResolverNode>: Send + Sync + 'static {
    /// Whether the engine may pass several selectors at once.
    const IS_BATCHING: bool;
    /// The name of the Rust type of the resolver, for its metadata.
    fn resolver_name() -> &'static str;
    /// Gives one result for each selector, in order.
    fn invoke(
        &self,
        executor: &NodeExecutor<T, Self>,
        selectors: &[NodeSelector],
        context: &Arc<dyn EngineExecutionContext>,
        instrumentation: Instrumentation<'_>,
    ) -> impl Future<Output = Result<Vec<NodeResult>, Throwable>> + Send
    where
        Self: Sized;
}

/// The executor of one node resolver, as the engine sees it.
pub(crate) struct NodeExecutor<T, I> {
    invoker: I,
    metadata: ResolverMetadata,
    fragments: Arc<FragmentDefinitions>,
    marker: PhantomData<fn() -> T>,
}
impl<T: ResolverNode, I: NodeInvoker<T>> NodeExecutor<T, I> {
    /// An executor that calls the resolver through `invoker`.
    pub fn new(invoker: I, fragments: Arc<FragmentDefinitions>, tenant: TenantModuleMetadata) -> Self {
        let metadata = ResolverMetadata::for_modern(I::resolver_name(), ResolverType::Node, Some(tenant));
        Self { invoker, metadata, fragments, marker: PhantomData }
    }
    /// The context that the resolver gets for one selector. Fails if the ID of the selector is not a global ID.
    fn context(
        &self,
        engine: &Arc<dyn EngineExecutionContext>,
        selector: &NodeSelector,
    ) -> Result<NodeContext<T>, Throwable> {
        NodeContext::new(ResolverContext::new(engine.clone(), self.fragments.clone()), selector)
    }
}
impl<T: ResolverNode, I: NodeInvoker<T>> NodeResolverExecutor for NodeExecutor<T, I> {
    fn type_name(&self) -> &str {
        T::NAME
    }
    fn metadata(&self) -> &ResolverMetadata {
        &self.metadata
    }
    fn is_batching(&self) -> bool {
        I::IS_BATCHING
    }
    fn is_selective(&self) -> bool {
        T::IS_SELECTIVE
    }
    fn resolve<'a>(
        &'a self,
        selectors: &'a [NodeSelector],
        context: &'a Arc<dyn EngineExecutionContext>,
        instrumentation: Instrumentation<'a>,
    ) -> BoxFuture<'a, Result<NodeResults, Throwable>> {
        async move {
            let results = self.invoker.invoke(self, selectors, context, instrumentation).await?;
            Ok(selectors.iter().cloned().zip(results).collect())
        }
        .boxed()
    }
}

/// Only an object that was built can be the result of a node resolver.
fn unwrap<T: Object>(node: T) -> NodeResult {
    match node.base().engine_object() {
        EngineObjectRef::Data(data) => Ok(data.clone()),
        EngineObjectRef::Node(_) => {
            let message = "NodeReference returned from node resolver. Use a GRT builder instead of Context.node_ref \
                           to construct your node object.";
            Err(TenantUsageException::new(message, None).into())
        }
        EngineObjectRef::RootField(_) => {
            Err(FrameworkException::new("RootFieldReference returned from node resolver", None).into())
        }
    }
}

impl<T: UnbatchedNode, R: NodeResolver<T>> NodeInvoker<T> for Unbatched<R> {
    const IS_BATCHING: bool = false;

    fn resolver_name() -> &'static str {
        type_name::<R>()
    }
    async fn invoke(
        &self,
        executor: &NodeExecutor<T, Self>,
        selectors: &[NodeSelector],
        context: &Arc<dyn EngineExecutionContext>,
        _: Instrumentation<'_>,
    ) -> Result<Vec<NodeResult>, Throwable> {
        let selector = single(selectors)?;
        let resolve = async {
            let context = executor.context(context, selector)?;
            let node = handle_tenant_errors_suspend(T::NAME, async { self.0.resolve(context).await }).await?;
            unwrap(node).map_err(|error| {
                if error.is_tenant() {
                    TenantResolverException::new(error, T::NAME).into()
                } else {
                    error
                }
            })
        };
        Ok(vec![resolve.await])
    }
}

impl<T: BatchedNode, R: BatchNodeResolver<T>> NodeInvoker<T> for Batched<R> {
    const IS_BATCHING: bool = true;

    fn resolver_name() -> &'static str {
        type_name::<R>()
    }
    async fn invoke(
        &self,
        executor: &NodeExecutor<T, Self>,
        selectors: &[NodeSelector],
        context: &Arc<dyn EngineExecutionContext>,
        instrumentation: Instrumentation<'_>,
    ) -> Result<Vec<NodeResult>, Throwable> {
        let metadata = &executor.metadata;
        if let Some(it) = instrumentation {
            it.instrumentation.on_batch_resolver_dispatch(metadata, selectors.len(), Some(&it.state));
        }
        let inputs: Result<Vec<_>, Throwable> = selectors
            .iter()
            .map(|selector| {
                let context = executor.context(&invocation_context_for(context, selector)?, selector)?;
                Ok(NodeBatchContext { internal_id: context.id().internal_id().to_owned(), context })
            })
            .collect();
        let invoke = |contexts: Vec<NodeContext<T>>| async move {
            if let Some(it) = instrumentation {
                it.instrumentation.on_batch_resolver_invocation(metadata, contexts.len(), Some(&it.state));
            }
            self.0.batch_resolve(contexts).await
        };
        let unwrap =
            |node: Result<T, Throwable>| node.and_then(unwrap).map_err(|error| attributed_to_resolver(error, T::NAME));
        Ok(execute_node_batch(inputs?, T::NAME, invoke, unwrap).await)
    }
}
