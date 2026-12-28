//! Adapts node resolvers of [`api`](crate::api) to the executors that the engine calls.
use std::future::Future;
use std::marker::PhantomData;
use std::sync::Arc;

use crate::api::object::{EngineObjectRef, Object};
use crate::api::resolver::{BatchNodeContext, BatchNodeResult, BatchedNode, ResolverNode, UnbatchedNode};
use crate::api::resolver_context::{NodeContext, ResolverContext};
use crate::api::support::node_batch::{execute_node_batch, NodeBatchContext};
use cortenql_engine::api::batch_execution_context::invocation_context_for;
use cortenql_engine::api::engine_execution_context::EngineExecutionContext;
use cortenql_engine::api::engine_object_data::EngineObjectData;
use cortenql_engine::api::global_id_codec::GlobalIDCodec;
use cortenql_engine::api::node_resolver_executor::{NodeResolverExecutor, NodeResults, NodeSelector};
use cortenql_engine::api::resolver_metadata::{ModuleMetadata, ResolverMetadata, ResolverType};
use cortenql_engine::api::JsonMap;
use cortenql_errors::exceptions::{
    handle_module_errors_async, is_module_error, FrameworkException, ResolverException, UsageException,
};
use cortenql_errors::throwable::Throwable;
use cortenql_graphql::parsed_selections::FragmentDefinitions;
use futures_util::future::{BoxFuture, FutureExt};

use crate::runtime::field_executor::{attributed_to_resolver, single, Batched, Unbatched};

/// The data of a node, or why it could not be resolved.
type NodeResult = Result<Arc<dyn EngineObjectData>, Throwable>;

/// How to call a node resolver: one node at a time or as a batch.
pub(crate) trait NodeInvoker<T: ResolverNode>: Send + Sync + 'static {
    /// Whether the engine may pass several selectors at once.
    const IS_BATCHING: bool;
    /// The path of the function, for its metadata.
    fn resolver_name(&self) -> &'static str;
    /// Gives one result for each selector, in order.
    fn invoke(
        &self,
        executor: &NodeExecutor<T, Self>,
        selectors: &[NodeSelector],
        context: &Arc<dyn EngineExecutionContext>,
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
    pub fn new(invoker: I, fragments: Arc<FragmentDefinitions>, module: ModuleMetadata) -> Self {
        let metadata = ResolverMetadata::new(invoker.resolver_name(), ResolverType::Node, Some(module));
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
    ) -> BoxFuture<'a, Result<NodeResults, Throwable>> {
        async move {
            let results = self.invoker.invoke(self, selectors, context).await?;
            let check = |(selector, result): (&NodeSelector, NodeResult)| {
                let codec = context.global_id_codec();
                (selector.clone(), result.and_then(|node| with_requested_id(node, &selector.id, T::NAME, &**codec)))
            };
            Ok(selectors.iter().zip(results).map(check).collect())
        }
        .boxed()
    }
}

/// Fails if the resolver set an ID that is not the requested one. The client always gets the requested ID, so without
/// this it would get the data of another object with it.
fn with_requested_id(
    node: Arc<dyn EngineObjectData>,
    requested: &str,
    type_name: &str,
    codec: &dyn GlobalIDCodec,
) -> NodeResult {
    // Without an ID, there is nothing to compare.
    let id =
        node.as_sync().and_then(|data| data.get_field("id", &JsonMap::new(), "id").ok()?).and_then(|id| id.to_json());
    let Some(id) = id.as_ref().and_then(|id| id.as_str()).filter(|id| *id != requested) else { return Ok(node) };
    // One ID can be written in several ways.
    let is_same = match (codec.deserialize(id), codec.deserialize(requested)) {
        (Ok(id), Ok(requested)) => id.type_name == requested.type_name && id.local_id == requested.local_id,
        _ => false,
    };
    if is_same {
        return Ok(node);
    }
    let message =
        format!("The node resolver for {type_name} was asked for the ID {requested} and gave the object {id}");
    Err(ResolverException::new(UsageException::new(message, None).into(), type_name).into())
}

/// Only an object that was built can be the result of a node resolver.
fn data_of_built_node<T: Object>(node: T) -> NodeResult {
    match node.base().engine_object() {
        EngineObjectRef::Data(data) => Ok(data.clone()),
        EngineObjectRef::Node(_) => {
            let message = "NodeReference returned from node resolver. Use a GRT builder instead of Context.node_ref \
                           to construct your node object.";
            Err(UsageException::new(message, None).into())
        }
        EngineObjectRef::RootField(_) => {
            Err(FrameworkException::new("RootFieldReference returned from node resolver", None).into())
        }
    }
}

impl<T: UnbatchedNode, R, O> NodeInvoker<T> for Unbatched<R>
where
    R: Fn(NodeContext<T>) -> O + Send + Sync + 'static,
    O: Future<Output = Result<T, Throwable>> + Send,
{
    const IS_BATCHING: bool = false;

    fn resolver_name(&self) -> &'static str {
        self.name
    }
    async fn invoke(
        &self,
        executor: &NodeExecutor<T, Self>,
        selectors: &[NodeSelector],
        context: &Arc<dyn EngineExecutionContext>,
    ) -> Result<Vec<NodeResult>, Throwable> {
        let selector = single(selectors)?;
        let resolve = async {
            let context = executor.context(context, selector)?;
            let node = handle_module_errors_async(T::NAME, async { (self.function)(context).await }).await?;
            data_of_built_node(node).map_err(|error| {
                if is_module_error(&error) {
                    ResolverException::new(error, T::NAME).into()
                } else {
                    error
                }
            })
        };
        Ok(vec![resolve.await])
    }
}

impl<T: BatchedNode, R, O> NodeInvoker<T> for Batched<R>
where
    R: Fn(BatchNodeContext<T>) -> O + Send + Sync + 'static,
    O: Future<Output = BatchNodeResult<T>> + Send,
{
    const IS_BATCHING: bool = true;

    fn resolver_name(&self) -> &'static str {
        self.name
    }
    async fn invoke(
        &self,
        executor: &NodeExecutor<T, Self>,
        selectors: &[NodeSelector],
        context: &Arc<dyn EngineExecutionContext>,
    ) -> Result<Vec<NodeResult>, Throwable> {
        let inputs: Result<Vec<_>, Throwable> = selectors
            .iter()
            .map(|selector| {
                let context = executor.context(&invocation_context_for(context, selector)?, selector)?;
                Ok(NodeBatchContext { internal_id: context.id().internal_id().to_owned(), context })
            })
            .collect();
        let invoke = |contexts: Vec<NodeContext<T>>| (self.function)(contexts);
        let to_engine = |node: Result<T, Throwable>| {
            node.and_then(data_of_built_node).map_err(|error| attributed_to_resolver(error, T::NAME))
        };
        Ok(execute_node_batch(inputs?, T::NAME, invoke, to_engine).await)
    }
}
