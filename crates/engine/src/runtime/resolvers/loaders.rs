//! Calls resolvers in batches, and the dispatchers that use them.
//!
//! There is one [`FieldDataLoader`] per field resolver and one [`NodeDataLoader`] per node resolver in a request.
//! [`FieldResolverDispatcherImpl`] and [`NodeResolverDispatcherImpl`] find the loader in the execution context and
//! load one key from it. The loader collects the keys of a tick, calls the executor once for all of them, and
//! caches results by key. Each load carries its execution context along, so that a batch knows the context of
//! every key.
use std::collections::HashMap;
use std::hash::Hash;
use std::sync::Arc;

use apollo_compiler::collections::IndexMap;
use cortenql_errors::throwable::{IllegalStateException, Throwable};
use futures_util::future::{BoxFuture, FutureExt};

use crate::api::engine_execution_context::EngineExecutionContext;
use crate::api::engine_object_data::EngineObjectData;
use crate::api::engine_selection_set::EngineSelectionSet;
use crate::api::engine_value::EngineValue;
use crate::api::field_resolver_executor::{FieldResolverExecutor, FieldSelector, SyncValueGetter};
use crate::api::node_resolver_executor::{NodeResolverExecutor, NodeSelector};
use crate::api::required_selection_set::RequiredSelectionSet;
use crate::api::resolver_instrumentation::ResolverInstrumentationContext;
use crate::api::resolver_metadata::ResolverMetadata;
use crate::api::selection_set_variable::SelectionSetVariable;
use crate::api::variable_definitions::VariableFromArgumentDefinitions;
use crate::api::variables_resolver::from_selection_set_variables;
use crate::api::JsonMap;
use crate::dataloader::loader::{BatchLoader, DataLoader, Loaded};
use crate::runtime::execution::context::{BatchContexts, EngineExecutionContextImpl};
use crate::runtime::resolvers::dispatcher::{EngineObjectDataFactory, FieldResolverDispatcher, NodeResolverDispatcher};
use crate::runtime::select::covers;

/// The execution context of one call.
type Context = Arc<dyn EngineExecutionContext>;
/// A resolved node.
type ObjectData = Arc<dyn EngineObjectData>;

/// Where a load came from.
#[derive(Clone)]
struct Invocation {
    /// The execution context of the field that asked for the load.
    context: Context,
    /// Present if the call of the resolver should be instrumented.
    instrumentation: Option<ResolverInstrumentationContext>,
}

/// The keys of a batch, and the invocation to call the executor with.
///
/// It has the context and the instrumentation of the first key. For more than one key, the context is a copy that
/// also knows the context of each key; `batch_contexts` puts them into the right map. Fails if the batch is empty.
fn batch_invocation<K: Clone + Eq + Hash>(
    batch: IndexMap<K, Invocation>,
    batch_contexts: impl FnOnce(HashMap<K, Context>) -> BatchContexts,
) -> Result<(Vec<K>, Invocation), Throwable> {
    let keys: Vec<_> = batch.keys().cloned().collect();
    let first = batch.values().next().cloned();
    let mut invocation = first.ok_or_else(|| illegal_state("A batch must have keys".into()))?;
    if keys.len() > 1 {
        let contexts = batch.into_iter().map(|(key, invocation)| (key, invocation.context)).collect();
        let context = EngineExecutionContextImpl::of(&invocation.context)?.for_batch(batch_contexts(contexts));
        invocation.context = Arc::new(context);
    }
    Ok((keys, invocation))
}

/// Calls `batch_resolve` of a field resolver for the selectors of one batch.
struct FieldBatchLoader(Arc<dyn FieldResolverExecutor>);
impl BatchLoader for FieldBatchLoader {
    type Key = Arc<FieldSelector>;
    /// A failure of the resolver is a value here, so that it is kept like one.
    type Value = Result<EngineValue, Throwable>;
    type Context = Invocation;
    /// Selectors are their own cache keys: equal selectors share one call.
    type CacheKey = Arc<FieldSelector>;

    fn load_batch(
        &self,
        batch: IndexMap<Self::Key, Invocation>,
    ) -> BoxFuture<'_, Loaded<Arc<FieldSelector>, Self::Value>> {
        async move {
            let contexts = |fields| BatchContexts { fields, ..BatchContexts::default() };
            let (selectors, invocation) = batch_invocation(batch, contexts)?;
            let instrumentation = invocation.instrumentation.as_ref();
            Ok(self.0.batch_resolve(&selectors, &invocation.context, instrumentation).await?.into_iter().collect())
        }
        .boxed()
    }
    fn is_batching(&self) -> bool {
        self.0.is_batching()
    }
    fn cache_key(&self, selector: &Arc<FieldSelector>) -> Arc<FieldSelector> {
        selector.clone()
    }
}

/// Loads the values of one field, for all objects of the request that have it.
pub struct FieldDataLoader {
    /// Batches and caches the calls.
    loader: DataLoader<FieldBatchLoader>,
    /// The id of the resolver, for error messages.
    resolver_id: String,
}
impl FieldDataLoader {
    /// Creates the loader of `resolver`. Its cache lives as long as the loader, so use one per request.
    pub fn new(resolver: Arc<dyn FieldResolverExecutor>) -> Self {
        Self { resolver_id: resolver.resolver_id().to_owned(), loader: DataLoader::new(FieldBatchLoader(resolver)) }
    }
    /// Resolves the field for one selector, in a batch with the other loads of the same tick.
    ///
    /// `Err` is the failure of the resolver, or of the batch that the selector was in. Fails with an illegal state
    /// if the resolver returned no result for the selector.
    pub async fn load(
        &self,
        selector: Arc<FieldSelector>,
        context: &Context,
        instrumentation: Option<&ResolverInstrumentationContext>,
    ) -> Result<EngineValue, Throwable> {
        let invocation = Invocation { context: context.clone(), instrumentation: instrumentation.cloned() };
        let result = self.loader.load(selector, invocation).await?;
        result.unwrap_or_else(|| {
            Err(illegal_state(format!("Received null FieldDataLoader value for field: {}", self.resolver_id)))
        })
    }
}

/// Calls a node resolver for the selectors of one batch.
struct NodeBatchLoader(Arc<dyn NodeResolverExecutor>);
impl BatchLoader for NodeBatchLoader {
    type Key = NodeSelector;
    type Value = Result<ObjectData, Throwable>;
    type Context = Invocation;
    /// The global id of the node.
    type CacheKey = String;

    fn load_batch(
        &self,
        batch: IndexMap<NodeSelector, Invocation>,
    ) -> BoxFuture<'_, Loaded<NodeSelector, Self::Value>> {
        async move {
            let contexts = |nodes| BatchContexts { nodes, ..BatchContexts::default() };
            let (selectors, invocation) = batch_invocation(batch, contexts)?;
            let instrumentation = invocation.instrumentation.as_ref();
            Ok(self.0.resolve(&selectors, &invocation.context, instrumentation).await?.into_iter().collect())
        }
        .boxed()
    }
    fn is_batching(&self) -> bool {
        self.0.is_batching()
    }
    fn cache_key(&self, selector: &NodeSelector) -> String {
        selector.id.clone()
    }
    /// The result of a selective resolver can only be used if its selections cover the new ones (`__typename` and a
    /// top-level `id` are always covered). If this cannot be decided, loading once more does no harm.
    fn can_share(&self, new: &NodeSelector, cached: &NodeSelector) -> bool {
        let covers = || covers(&*cached.selections, &*new.selections, &["__typename"], &["id"]).unwrap_or(false);
        !self.0.is_selective() || *new.selections == *cached.selections || covers()
    }
}

/// Loads the nodes of one type. A selective resolver is not called again for selections that an
/// earlier call covers.
pub struct NodeDataLoader(DataLoader<NodeBatchLoader>);
impl NodeDataLoader {
    /// Creates the loader of `resolver`. Its cache lives as long as the loader, so use one per request.
    pub fn new(resolver: Arc<dyn NodeResolverExecutor>) -> Self {
        Self(DataLoader::new(NodeBatchLoader(resolver)))
    }
    /// Resolves one node, in a batch with the other loads of the same tick.
    ///
    /// `Err` is the failure of the resolver, or of the batch that the node was in. Fails with an illegal state if the
    /// resolver returned no result for the selector.
    pub async fn load(
        &self,
        selector: NodeSelector,
        context: &Context,
        instrumentation: Option<&ResolverInstrumentationContext>,
    ) -> Result<ObjectData, Throwable> {
        let id = selector.id.clone();
        let invocation = Invocation { context: context.clone(), instrumentation: instrumentation.cloned() };
        let result = self.0.load(selector, invocation).await?;
        result.unwrap_or_else(|| Err(illegal_state(format!("Received null NodeDataLoader value for node ID: {id}"))))
    }
}

/// Runs the resolver of a field through the loader of the request.
pub struct FieldResolverDispatcherImpl {
    /// The executor of the tenant module.
    resolver: Arc<dyn FieldResolverExecutor>,
    /// What the resolver requires on its parent, with variables from arguments added.
    object_selection_set: Option<Arc<RequiredSelectionSet>>,
    /// What the resolver requires on the query type, with variables from arguments added.
    query_selection_set: Option<Arc<RequiredSelectionSet>>,
}
impl FieldResolverDispatcherImpl {
    /// Wraps `resolver`, and binds the variables that it takes from arguments into its required selection sets.
    ///
    /// Fails if a variable from an argument is not declared correctly.
    pub fn new(resolver: Arc<dyn FieldResolverExecutor>) -> Result<Self, Throwable> {
        let arguments = resolver.argument_variables();
        let adapt = |required: Option<&Arc<RequiredSelectionSet>>| {
            required.map(|required| with_argument_variables(required, arguments)).transpose()
        };
        Ok(Self {
            object_selection_set: adapt(resolver.object_selection_set())?,
            query_selection_set: adapt(resolver.query_selection_set())?,
            resolver,
        })
    }
}

/// A copy of `required` whose variables in `arguments` are resolved from the arguments of the field.
///
/// Variables that are bound to an argument replace resolvers for the same variables. The set is returned as it is
/// if no variable comes from an argument.
fn with_argument_variables(
    required: &Arc<RequiredSelectionSet>,
    arguments: &VariableFromArgumentDefinitions,
) -> Result<Arc<RequiredSelectionSet>, Throwable> {
    if arguments.variables.is_empty() {
        return Ok(required.clone());
    }
    let provides_argument = |name: &String| arguments.variables.contains_key(name);
    let others = required.variables_resolvers().iter();
    let mut resolvers: Vec<_> =
        others.filter(|resolver| !resolver.variable_names().iter().any(provides_argument)).cloned().collect();
    let variables = arguments.variables.iter().map(|(name, path)| SelectionSetVariable::from_argument(name, path));
    let variables: Vec<_> = variables.collect();
    let selections = required.selections();
    let attribution = required.attribution();
    resolvers.extend(from_selection_set_variables(Some(selections), Some(selections), &variables, false, attribution)?);
    let adapted = RequiredSelectionSet::new(selections.clone(), resolvers, required.for_checker())?
        .with_attribution(attribution.cloned())
        .with_execution_condition(required.execution_condition().clone());
    Ok(Arc::new(adapted))
}

impl FieldResolverDispatcher for FieldResolverDispatcherImpl {
    fn object_selection_set(&self) -> Option<&Arc<RequiredSelectionSet>> {
        self.object_selection_set.as_ref()
    }
    fn query_selection_set(&self) -> Option<&Arc<RequiredSelectionSet>> {
        self.query_selection_set.as_ref()
    }
    fn is_selective(&self) -> bool {
        self.resolver.is_selective()
    }
    fn has_required_selection_sets(&self) -> bool {
        self.resolver.has_required_selection_sets()
    }
    fn resolver_metadata(&self) -> &ResolverMetadata {
        self.resolver.metadata()
    }
    fn resolve<'a>(
        &'a self,
        arguments: JsonMap,
        object_value: Arc<dyn EngineObjectDataFactory>,
        query_value: Arc<dyn EngineObjectDataFactory>,
        selections: Option<Arc<dyn EngineSelectionSet>>,
        context: &'a Context,
        instrumentation: Option<&'a ResolverInstrumentationContext>,
    ) -> BoxFuture<'a, Result<EngineValue, Throwable>> {
        async move {
            let loader = EngineExecutionContextImpl::of(context)?.field_data_loader(&self.resolver);
            let selector = FieldSelector {
                arguments,
                selections,
                sync_object_value_getter: getter(object_value),
                sync_query_value_getter: getter(query_value),
            };
            loader.load(Arc::new(selector), context, instrumentation).await
        }
        .boxed()
    }
}
/// Wraps a factory as the getter that a selector carries. The data is created without instrumentation.
fn getter(factory: Arc<dyn EngineObjectDataFactory>) -> SyncValueGetter {
    Arc::new(move || {
        let factory = factory.clone();
        async move { factory.create(None).await }.boxed()
    })
}

/// Runs the resolver of a node type through the loader of the request.
pub struct NodeResolverDispatcherImpl {
    /// The executor of the tenant module.
    resolver: Arc<dyn NodeResolverExecutor>,
}
impl NodeResolverDispatcherImpl {
    /// Wraps `resolver`.
    pub fn new(resolver: Arc<dyn NodeResolverExecutor>) -> Self {
        Self { resolver }
    }
}
impl NodeResolverDispatcher for NodeResolverDispatcherImpl {
    fn resolver_metadata(&self) -> &ResolverMetadata {
        self.resolver.metadata()
    }
    fn is_selective(&self) -> bool {
        self.resolver.is_selective()
    }
    fn is_batching(&self) -> bool {
        self.resolver.is_batching()
    }
    fn resolve<'a>(
        &'a self,
        id: &'a str,
        selections: Arc<dyn EngineSelectionSet>,
        context: &'a Context,
        instrumentation: Option<&'a ResolverInstrumentationContext>,
    ) -> BoxFuture<'a, Result<ObjectData, Throwable>> {
        async move {
            let loader = EngineExecutionContextImpl::of(context)?.request.node_data_loader(&self.resolver);
            loader.load(NodeSelector { id: id.to_owned(), selections }, context, instrumentation).await
        }
        .boxed()
    }
}

/// An `IllegalStateException` with this message.
fn illegal_state(message: String) -> Throwable {
    IllegalStateException(message).into()
}
