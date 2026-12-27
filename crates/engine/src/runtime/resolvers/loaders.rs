//! Calls resolvers in batches, and the dispatchers that use them.
//!
//! There is one [`FieldDataLoader`] per field resolver and one [`NodeDataLoader`] per node resolver in a request.
//! [`FieldResolverDispatcherImpl`] and [`NodeResolverDispatcherImpl`] find the loader in the execution context and
//! load one key from it. The loader collects the keys of a tick, calls the executor once for all of them, and
//! caches results by key. Each load carries its execution context along, so that a batch knows the context of
//! every key.
use std::collections::HashMap;
use std::hash::Hash;
use std::pin::pin;
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
use std::sync::Arc;

use apollo_compiler::collections::IndexMap;
use cortenql_errors::throwable::Throwable;
use futures_util::future::{join, select, BoxFuture, FutureExt};

use crate::api::caller::Caller;
use crate::api::engine_execution_context::EngineExecutionContext;
use crate::api::engine_object_data::EngineObjectData;
use crate::api::engine_selection_set::EngineSelectionSet;
use crate::api::engine_value::EngineValue;
use crate::api::execution_attribution::ExecutionAttribution;
use crate::api::field_resolver_executor::{FieldResolverExecutor, FieldSelector, SyncValueGetter};
use crate::api::node_resolver_executor::{NodeResolverExecutor, NodeSelector};
use crate::api::required_selection_set::RequiredSelectionSet;
use crate::api::resolver_metadata::ResolverMetadata;
use crate::api::selection_set_variable::SelectionSetVariable;
use crate::api::variable_definitions::VariableFromArgumentDefinitions;
use crate::api::variables_resolver::from_selection_set_variables;
use crate::api::JsonMap;
use crate::dataloader::loader::{BatchLoader, DataLoader, Loaded};
use crate::dataloader::waits::{CallId, Waits};
use crate::runtime::execution::context::{BatchContexts, EngineExecutionContextImpl};
use crate::runtime::execution::field_helpers::illegal_state;
use crate::runtime::execution::object_engine_result::LazyResolutionResult;
use crate::runtime::instrumentation::ResolverCall;
use crate::runtime::resolvers::dispatcher::{EngineObjectDataFactory, FieldResolverDispatcher, NodeResolverDispatcher};
use crate::runtime::select::covers;
use crate::runtime::value::Value;

/// The execution context of one call.
type Context = Arc<dyn EngineExecutionContext>;
/// A resolved node.
type ObjectData = Arc<dyn EngineObjectData>;

/// The keys of a batch, and the context to call the executor with.
///
/// It is the context of the first key. For more than one key, it is a copy that also knows the context of each key;
/// `batch_contexts` puts them into the right map. Fails if the batch is empty.
///
/// If the resolver is batching, others can wait for the call as well, so nothing that it executes may end when the
/// caller of one key is cancelled. Otherwise the call itself ends with its caller.
fn batch_context<K: Clone + Eq + Hash>(
    mut batch: IndexMap<K, Context>,
    call: CallId,
    is_batching: bool,
    batch_contexts: impl FnOnce(HashMap<K, Context>) -> BatchContexts,
) -> Result<(Vec<K>, Context), Throwable> {
    let keys: Vec<_> = batch.keys().cloned().collect();
    for context in batch.values_mut() {
        if is_batching {
            *context = Arc::new(EngineExecutionContextImpl::of(context)?.clone().outside_of_part());
        }
        EngineExecutionContextImpl::of(context)?.set_call(call);
    }
    let first = batch.values().next().cloned();
    let first = first.ok_or_else(|| illegal_state("A batch must have keys"))?;
    if keys.len() == 1 {
        return Ok((keys, first));
    }
    let contexts = batch_contexts(batch.into_iter().collect());
    let context = EngineExecutionContextImpl::of(&first)?.for_batch(contexts);
    context.set_call(call);
    Ok((keys, Arc::new(context)))
}

/// The call whose resolver executes the selections that this context is in.
fn caller(context: &Context) -> Option<CallId> {
    EngineExecutionContextImpl::of(context).ok()?.execution.as_ref()?.plan.for_call
}

/// Calls `batch_resolve` of a field resolver for the selectors of one batch.
struct FieldBatchLoader(Arc<dyn FieldResolverExecutor>);
impl BatchLoader for FieldBatchLoader {
    type Key = Arc<FieldSelector>;
    /// A failure of the resolver is a value here, so that it is kept like one.
    type Value = Result<EngineValue, Throwable>;
    type Context = Context;
    /// Selectors are their own cache keys: equal selectors share one call.
    type CacheKey = Arc<FieldSelector>;

    fn load_batch(
        &self,
        batch: IndexMap<Self::Key, Context>,
        call: CallId,
    ) -> BoxFuture<'_, Loaded<Arc<FieldSelector>, Self::Value>> {
        async move {
            let contexts = |fields| BatchContexts { fields, ..BatchContexts::default() };
            let (selectors, context) = batch_context(batch, call, self.0.is_batching(), contexts)?;
            Ok(self.0.batch_resolve(&selectors, &context).await?.into_iter().collect())
        }
        .boxed()
    }
    fn is_batching(&self) -> bool {
        self.0.is_batching()
    }
    fn caller(&self, context: &Context) -> Option<CallId> {
        caller(context)
    }
    /// How many operations the field is within, and whether a resolver called one of them. The batch waits for the
    /// required data of all its items. If a resolver needs an operation for that, and the operation needs this field too,
    /// both would wait for each other in one batch.
    fn group(&self, context: &Context) -> usize {
        let place = EngineExecutionContextImpl::of(context).ok().and_then(|context| context.execution.as_ref());
        place.map_or(0, |place| 2 * place.plan.operation_depth + usize::from(place.plan.for_call.is_some()))
    }
    fn describe(&self, _selector: &Arc<FieldSelector>) -> String {
        format!("The field {}", self.0.resolver_id())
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
    pub fn new(resolver: Arc<dyn FieldResolverExecutor>, waits: Arc<Waits>) -> Self {
        let resolver_id = resolver.resolver_id().to_owned();
        Self { resolver_id, loader: DataLoader::new(FieldBatchLoader(resolver), waits) }
    }
    /// Resolves the field for one selector, in a batch with the other loads of the same tick.
    ///
    /// `Err` is the failure of the resolver, or of the batch that the selector was in. Fails with an illegal state
    /// if the resolver returned no result for the selector.
    pub async fn load(&self, selector: Arc<FieldSelector>, context: &Context) -> Result<EngineValue, Throwable> {
        let result = self.loader.load(selector, context.clone()).await?;
        result.unwrap_or_else(|| {
            Err(illegal_state(format!("Received null FieldDataLoader value for field: {}", self.resolver_id)))
        })
    }
}

/// Calls a node resolver for the selectors of one batch.
struct NodeBatchLoader {
    resolver: Arc<dyn NodeResolverExecutor>,
    /// How many selections were compared so far, see [`covers`].
    comparisons: AtomicUsize,
    /// How many fields were compared so far to find equal selections.
    compared_fields: AtomicUsize,
}
/// Above this, a node is loaded again.
const MAX_COMPARED_FIELDS: usize = 3_000_000;
impl BatchLoader for NodeBatchLoader {
    type Key = NodeSelector;
    type Value = Result<ObjectData, Throwable>;
    type Context = Context;
    /// The global id of the node.
    type CacheKey = String;

    fn load_batch(
        &self,
        batch: IndexMap<NodeSelector, Context>,
        call: CallId,
    ) -> BoxFuture<'_, Loaded<NodeSelector, Self::Value>> {
        async move {
            let contexts = |nodes| BatchContexts { nodes, ..BatchContexts::default() };
            let (selectors, context) = batch_context(batch, call, self.resolver.is_batching(), contexts)?;
            Ok(self.resolver.resolve(&selectors, &context).await?.into_iter().collect())
        }
        .boxed()
    }
    fn is_batching(&self) -> bool {
        self.resolver.is_batching()
    }
    fn caller(&self, context: &Context) -> Option<CallId> {
        caller(context)
    }
    fn describe(&self, selector: &NodeSelector) -> String {
        format!("The {} with the ID {}", self.resolver.type_name(), selector.id)
    }
    fn cache_key(&self, selector: &NodeSelector) -> String {
        selector.id.clone()
    }
    /// The result of a selective resolver can only be used if its selections cover the new ones (`__typename` and a
    /// top-level `id` are always covered). If this cannot be decided, loading once more does no harm.
    fn can_share(&self, new: &NodeSelector, cached: &NodeSelector) -> bool {
        let covers = || covers(&*cached.selections, &*new.selections, &["__typename"], &["id"], &self.comparisons);
        // Fields of equal selections are compared one by one, for each result that there is of the node.
        let is_equal = || {
            if self.compared_fields.load(Relaxed) > MAX_COMPARED_FIELDS {
                return false;
            }
            self.compared_fields.fetch_add(new.selections.selections().len(), Relaxed);
            *new.selections == *cached.selections
        };
        !self.resolver.is_selective() || is_equal() || covers().unwrap_or(false)
    }
}

/// Loads the nodes of one type. A selective resolver is not called again for selections that an
/// earlier call covers.
pub struct NodeDataLoader(DataLoader<NodeBatchLoader>);
impl NodeDataLoader {
    /// Creates the loader of `resolver`. Its cache lives as long as the loader, so use one per request.
    pub fn new(resolver: Arc<dyn NodeResolverExecutor>, waits: Arc<Waits>) -> Self {
        let loader =
            NodeBatchLoader { resolver, comparisons: AtomicUsize::new(0), compared_fields: AtomicUsize::new(0) };
        Self(DataLoader::new(loader, waits))
    }
    /// Resolves one node, in a batch with the other loads of the same tick.
    ///
    /// `Err` is the failure of the resolver, or of the batch that the node was in. Fails with an illegal state if the
    /// resolver returned no result for the selector.
    pub async fn load(&self, selector: NodeSelector, context: &Context) -> Result<ObjectData, Throwable> {
        let id = selector.id.clone();
        let result = self.0.load(selector, context.clone()).await?;
        result.unwrap_or_else(|| Err(illegal_state(format!("Received null NodeDataLoader value for node ID: {id}"))))
    }
}

/// The context for a resolver. What it executes is attributed to it.
fn resolver_context(context: &Context, metadata: &ResolverMetadata) -> Result<EngineExecutionContextImpl, Throwable> {
    let attribution = ExecutionAttribution::from_resolver(&metadata.name);
    Ok(EngineExecutionContextImpl::of(context)?.clone().with_attribution(attribution))
}

/// Runs the resolver of a field through the loader of the request, and the instrumentation around it.
pub struct FieldResolverDispatcherImpl {
    /// The executor of the module.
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
        .with_attribution(attribution.cloned());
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
    fn resolver_metadata(&self) -> &ResolverMetadata {
        self.resolver.metadata()
    }
    fn resolve<'a>(
        &'a self,
        arguments: Arc<JsonMap>,
        object_value: Arc<dyn EngineObjectDataFactory>,
        query_value: Arc<dyn EngineObjectDataFactory>,
        selections: Option<Arc<dyn EngineSelectionSet>>,
        context: &'a Context,
    ) -> BoxFuture<'a, Result<EngineValue, Throwable>> {
        async move {
            let context = resolver_context(context, self.resolver_metadata())?;
            let is_called = context.execution.as_ref().is_some_and(|place| place.plan.for_call.is_some());
            if self.resolver.is_batching() && is_called {
                // Another resolver waits for this field. If the data of another item needs what that resolver gives, it
                // must not hold up this one. So an item only joins once its own data is there. The resolver gets the
                // failure when it reads the data.
                let _ = join(object_value.create(), query_value.create()).await;
            }
            if self.resolver.is_batching() && self.object_selection_set.is_some() {
                wait_for_object(&context, &*object_value).await?;
            }
            let resolver = ResolverCall {
                metadata: self.resolver_metadata(),
                coordinate: context.current_resolver.as_ref().and_then(Caller::coordinate),
                path: context.field_path.as_ref(),
                operation_name: context.operation_name(),
            };
            let selector = FieldSelector {
                arguments,
                selections,
                sync_object_value_getter: getter(object_value),
                sync_query_value_getter: getter(query_value),
            };
            let load = async {
                let loader = context.request.field_data_loader(&self.resolver);
                loader.load(Arc::new(selector), &(Arc::new(context.clone()) as Context)).await
            };
            context.request.instrumentation.around_resolver(resolver, load.boxed()).await
        }
        .boxed()
    }
}
/// Waits until the object of the field is there, if it comes from a reference, or until all that the resolver requires
/// of it is. The `id` of a node is known before the node is loaded, and a resolver that only needs that should not wait.
///
/// The batch waits for the required data of all its items. If an item that still needs its object were in it, the batch
/// would hang when that object needs another item of the same batch, for its access check for example.
///
/// Fails if there is no object. Nobody sees the field then, and reading the object would fail for the whole batch.
async fn wait_for_object(
    context: &EngineExecutionContextImpl,
    required: &dyn EngineObjectDataFactory,
) -> Result<(), Throwable> {
    let Some(parameters) = &context.execution else { return Ok(()) };
    let object = &parameters.current_object_engine_result;
    // The resolver gets the failure of what it requires when it reads that.
    select(pin!(object.resolution().wait()), required.create()).await;
    match object.resolution() {
        Value::Failed(failure) => Err(failure),
        Value::Ready(LazyResolutionResult::Null) => Err(illegal_state("There is no object to resolve the field for")),
        Value::Ready(LazyResolutionResult::Value) | Value::Pending(_) => Ok(()),
    }
}
/// Wraps a factory as the getter that a selector carries.
fn getter(factory: Arc<dyn EngineObjectDataFactory>) -> SyncValueGetter {
    Arc::new(move || {
        let factory = factory.clone();
        async move { factory.create().await }.boxed()
    })
}

/// Runs the resolver of a node type through the loader of the request, and the instrumentation around it.
pub struct NodeResolverDispatcherImpl {
    /// The executor of the module.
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
    ) -> BoxFuture<'a, Result<ObjectData, Throwable>> {
        async move {
            let context = resolver_context(context, self.resolver_metadata())?;
            let resolver = ResolverCall {
                metadata: self.resolver_metadata(),
                coordinate: None,
                path: None,
                operation_name: context.operation_name(),
            };
            let load = async {
                let loader = context.request.node_data_loader(&self.resolver);
                let selector = NodeSelector { id: id.to_owned(), selections };
                loader.load(selector, &(Arc::new(context.clone()) as Context)).await.map(EngineValue::Object)
            };
            match context.request.instrumentation.around_resolver(resolver, load.boxed()).await? {
                EngineValue::Object(data) => Ok(data),
                other => Err(illegal_state(format!("Expected the instrumentation to return an object, got {other:?}"))),
            }
        }
        .boxed()
    }
}
