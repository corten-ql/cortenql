//! Calls resolvers in batches, and the dispatchers that use them.
//!
//! There is one [`FieldDataLoader`] per field resolver and one [`NodeDataLoader`] per node resolver in a request.
//! [`FieldResolverDispatcher`] and [`NodeResolverDispatcher`] find the loader in the execution context and
//! load one key from it. The loader collects the keys until all tasks of the request wait, calls the executor once
//! for all of them, and caches results by key. Each load carries its execution context along, so that a batch knows
//! the context of every key.
use std::collections::HashMap;
use std::hash::Hash;
use std::pin::pin;
use std::sync::Arc;

use apollo_compiler::collections::IndexMap;
use cortenql_errors::error::Error;
use futures_util::future::{join, ready, select, BoxFuture, FutureExt};

use crate::api::caller::Caller;
use crate::api::engine_execution_context::EngineExecutionContext;
use crate::api::engine_object_data::{EngineObjectData, SyncEngineObjectData};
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
use crate::dataloader::loader::{BatchLoader, CallId, DataLoader, Loaded};
use crate::runtime::execution::context::{BatchContexts, EngineExecutionContextImpl};
use crate::runtime::execution::field_helpers::internal_error;
use crate::runtime::execution::object_engine_result::LazyResolutionResult;
use crate::runtime::instrumentation::ResolverCall;
use crate::runtime::object_data::sync::SyncProxyEngineObjectData;
use crate::runtime::resolvers::dispatcher::EngineObjectDataFactory;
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
) -> Result<(Vec<K>, Context), Error> {
    let keys: Vec<_> = batch.keys().cloned().collect();
    for context in batch.values_mut() {
        if is_batching {
            let own = EngineExecutionContextImpl::of(context)?;
            if own.is_in_part() {
                *context = Arc::new(own.clone().outside_of_part());
            }
        }
        EngineExecutionContextImpl::of(context)?.set_call(call);
    }
    let first = batch.values().next().cloned();
    let first = first.ok_or_else(|| internal_error("A batch must have keys"))?;
    if keys.len() == 1 {
        return Ok((keys, first));
    }
    // Usually all come from one place, and then there is nothing to tell apart.
    let contexts = match batch.values().all(|context| Arc::ptr_eq(context, &first)) {
        true => BatchContexts { shared: Some(first.clone()), ..BatchContexts::default() },
        false => batch_contexts(batch.into_iter().collect()),
    };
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
    type Value = Result<EngineValue, Error>;
    type Context = Context;
    type CacheKey = ();

    fn load_batch(
        &self,
        batch: IndexMap<Self::Key, Context>,
        call: CallId,
    ) -> BoxFuture<'_, Loaded<Arc<FieldSelector>, Self::Value>> {
        async move {
            let contexts = |fields| BatchContexts { fields, ..BatchContexts::default() };
            let (selectors, context) = batch_context(batch, call, self.0.is_batching(), contexts)?;
            self.0.batch_resolve(&selectors, &context).await
        }
        .boxed()
    }
    fn is_batching(&self) -> bool {
        self.0.is_batching()
    }
    fn caller(&self, context: &Context) -> Option<CallId> {
        caller(context)
    }
    /// How many operations the field is within. The batch waits for the required data of all its items. If a resolver
    /// needs an operation for that, and the operation needs this field too, both would wait for each other in one batch.
    fn group(&self, context: &Context) -> usize {
        let context = EngineExecutionContextImpl::of(context).ok();
        context.and_then(|context| context.execution.as_ref()).map_or(0, |place| place.plan.operation_depth)
    }
    /// Each item has a selector of its own, so nothing would be found.
    fn cache_key(&self, _: &Arc<FieldSelector>) -> Option<()> {
        None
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
        let resolver_id = resolver.resolver_id().to_owned();
        Self { resolver_id, loader: DataLoader::new(FieldBatchLoader(resolver)) }
    }
    /// Resolves the field for one selector, in a batch with the other loads that are made before all tasks wait.
    ///
    /// `Err` is the failure of the resolver, or of the batch that the selector was in. Also fails
    /// if the resolver returned no result for the selector.
    pub async fn load(&self, selector: Arc<FieldSelector>, context: &Context) -> Result<EngineValue, Error> {
        let result = self.loader.load(selector, context.clone()).await?;
        result.unwrap_or_else(|| {
            Err(Error::message(format!("Received null FieldDataLoader value for field: {}", self.resolver_id)))
        })
    }
    /// The same for several selectors from one place, with the results in their order.
    pub async fn load_all(
        &self,
        selectors: Vec<Arc<FieldSelector>>,
        context: &Context,
    ) -> Vec<Result<EngineValue, Error>> {
        let missing = || Error::message(format!("Received null FieldDataLoader value for field: {}", self.resolver_id));
        let results = self.loader.load_all(selectors, context).await;
        results.into_iter().map(|result| result?.unwrap_or_else(|| Err(missing()))).collect()
    }
}

/// Calls a node resolver for the selectors of one batch.
struct NodeBatchLoader {
    resolver: Arc<dyn NodeResolverExecutor>,
}
impl BatchLoader for NodeBatchLoader {
    type Key = NodeSelector;
    type Value = Result<ObjectData, Error>;
    type Context = Context;
    /// The global ID of the node, and what is selected on it if the resolver is selective.
    type CacheKey = (String, Option<Arc<dyn EngineSelectionSet>>);

    fn load_batch(
        &self,
        batch: IndexMap<NodeSelector, Context>,
        call: CallId,
    ) -> BoxFuture<'_, Loaded<NodeSelector, Self::Value>> {
        async move {
            let contexts = |nodes| BatchContexts { nodes, ..BatchContexts::default() };
            let (selectors, context) = batch_context(batch, call, self.resolver.is_batching(), contexts)?;
            self.resolver.resolve(&selectors, &context).await
        }
        .boxed()
    }
    fn is_batching(&self) -> bool {
        self.resolver.is_batching()
    }
    fn caller(&self, context: &Context) -> Option<CallId> {
        caller(context)
    }
    /// The result of a selective resolver can only be used for the same selections.
    fn cache_key(&self, selector: &NodeSelector) -> Option<Self::CacheKey> {
        Some((selector.id.clone(), self.resolver.is_selective().then(|| selector.selections.clone())))
    }
}

/// Loads the nodes of one type. A selective resolver is only called again for a node if other fields are needed of it.
pub struct NodeDataLoader(DataLoader<NodeBatchLoader>);
impl NodeDataLoader {
    /// Creates the loader of `resolver`. Its cache lives as long as the loader, so use one per request.
    pub fn new(resolver: Arc<dyn NodeResolverExecutor>) -> Self {
        Self(DataLoader::new(NodeBatchLoader { resolver }))
    }
    /// Resolves one node, in a batch with the other loads that are made before all tasks wait.
    ///
    /// `Err` is the failure of the resolver, or of the batch that the node was in. Also fails if the
    /// resolver returned no result for the selector.
    pub async fn load(&self, selector: NodeSelector, context: &Context) -> Result<ObjectData, Error> {
        let id = selector.id.clone();
        let result = self.0.load(selector, context.clone()).await?;
        result.unwrap_or_else(|| Err(Error::message(format!("Received null NodeDataLoader value for node ID: {id}"))))
    }
    /// The same for several nodes, with the results in the order of the selectors.
    pub async fn load_all(&self, selectors: Vec<NodeSelector>, context: &Context) -> Vec<Result<ObjectData, Error>> {
        let results = self.0.load_all(selectors, context).await;
        let missing = || Error::message("Received null NodeDataLoader value");
        results.into_iter().map(|result| result?.unwrap_or_else(|| Err(missing()))).collect()
    }
}

/// The context for a resolver. What it executes is attributed to it.
fn resolver_context(
    context: &Context,
    attribution: &ExecutionAttribution,
) -> Result<Arc<EngineExecutionContextImpl>, Error> {
    Ok(Arc::new(EngineExecutionContextImpl::of(context)?.clone().with_attribution(attribution.clone())))
}

/// Runs the resolver of a field through the loader of the request, and the instrumentation around it.
pub struct FieldResolverDispatcher {
    /// The executor of the module.
    resolver: Arc<dyn FieldResolverExecutor>,
    /// Of what the resolver executes.
    attribution: ExecutionAttribution,
    /// What the resolver requires on its parent, with variables from arguments added.
    object_selection_set: Option<Arc<RequiredSelectionSet>>,
    /// What the resolver requires on the query type, with variables from arguments added.
    query_selection_set: Option<Arc<RequiredSelectionSet>>,
}
impl FieldResolverDispatcher {
    /// Wraps `resolver`, and binds the variables that it takes from arguments into its required selection sets.
    ///
    /// Fails if a variable from an argument is not declared correctly.
    pub fn new(resolver: Arc<dyn FieldResolverExecutor>) -> Result<Self, Error> {
        let arguments = resolver.argument_variables();
        let adapt = |required: Option<&Arc<RequiredSelectionSet>>| {
            required.map(|required| with_argument_variables(required, arguments)).transpose()
        };
        Ok(Self {
            object_selection_set: adapt(resolver.object_selection_set())?,
            query_selection_set: adapt(resolver.query_selection_set())?,
            attribution: ExecutionAttribution::from_resolver(&resolver.metadata().name),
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
) -> Result<Arc<RequiredSelectionSet>, Error> {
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

impl FieldResolverDispatcher {
    /// The selections that the resolver requires on its parent object.
    pub fn object_selection_set(&self) -> Option<&Arc<RequiredSelectionSet>> {
        self.object_selection_set.as_ref()
    }
    /// The selections that the resolver requires on the query type.
    pub fn query_selection_set(&self) -> Option<&Arc<RequiredSelectionSet>> {
        self.query_selection_set.as_ref()
    }
    /// Whether the resolver takes several objects in one call.
    pub fn is_batching(&self) -> bool {
        self.resolver.is_batching()
    }
    /// Resolves the field for all `objects` of one place, with the same arguments. The results are in their order.
    ///
    /// For resolvers that take several objects in one call and require nothing of the query type. Does not call the
    /// instrumentation.
    pub async fn resolve_all(
        &self,
        arguments: &Arc<JsonMap>,
        objects: Vec<Arc<dyn SyncEngineObjectData>>,
        selections: Option<Arc<dyn EngineSelectionSet>>,
        context: &Context,
    ) -> Vec<Result<EngineValue, Error>> {
        let context = match resolver_context(context, &self.attribution) {
            Ok(context) => context,
            Err(failure) => return objects.iter().map(|_| Err(failure.clone())).collect(),
        };
        let query_type = context.full_schema().schema().get_object("Query").cloned();
        let no_query: SyncValueGetter = Arc::new(move || {
            let message = "add it to @Resolver's queryValueFragment before accessing it via Context.queryValue";
            let query = query_type.clone().map(|ty| SyncProxyEngineObjectData::empty(ty, message));
            let query = query.map(|query| Arc::new(query) as Arc<dyn SyncEngineObjectData>);
            ready(query.ok_or_else(|| internal_error("There is no query type"))).boxed()
        });
        let selector = |object: Arc<dyn SyncEngineObjectData>| {
            Arc::new(FieldSelector {
                arguments: arguments.clone(),
                selections: selections.clone(),
                sync_object_value_getter: Arc::new(move || ready(Ok(object.clone())).boxed()),
                sync_query_value_getter: no_query.clone(),
            })
        };
        let selectors = objects.into_iter().map(selector).collect();
        let loader = context.request.field_data_loader(&self.resolver);
        loader.load_all(selectors, &(context.clone() as Context)).await
    }
    /// Whether the result depends on what is selected on the field.
    pub fn is_selective(&self) -> bool {
        self.resolver.is_selective()
    }
    /// Describes the resolver for instrumentation and error reports.
    pub fn resolver_metadata(&self) -> &ResolverMetadata {
        self.resolver.metadata()
    }
    /// Runs the resolver for one field of one object and returns its value.
    ///
    /// `object_value` and `query_value` create the data for the required selections, and are only used if the resolver
    /// reads them. `selections` is what the operation selects on the field, or `None` if its type has no fields.
    /// `Err` is the failure of the resolver or of the machinery around it.
    pub fn resolve<'a>(
        &'a self,
        arguments: Arc<JsonMap>,
        object_value: Arc<dyn EngineObjectDataFactory>,
        query_value: Arc<dyn EngineObjectDataFactory>,
        selections: Option<Arc<dyn EngineSelectionSet>>,
        context: &'a Context,
    ) -> BoxFuture<'a, Result<EngineValue, Error>> {
        async move {
            let context = resolver_context(context, &self.attribution)?;
            let is_nested = context.execution.as_ref().is_some_and(|place| place.plan.operation_depth > 0);
            let is_waiting = object_value.known().is_none();
            if self.resolver.is_batching() && is_nested {
                // A resolver or the root field behind a reference waits for this field. The data of another item can need
                // what that gives, and must not hold up this item then. So each joins the batch once its own data is
                // there. The resolver gets the failure when it reads the data.
                let _ = join(object_value.create(), query_value.create()).await;
            }
            if self.resolver.is_batching() && self.object_selection_set.is_some() && is_waiting {
                wait_for_object(&context, &*object_value).await?;
            }
            let resolver = ResolverCall {
                metadata: self.resolver_metadata(),
                coordinate: context.current_resolver.as_deref().and_then(Caller::coordinate),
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
                loader.load(Arc::new(selector), &(context.clone() as Context)).await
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
) -> Result<(), Error> {
    let Some(parameters) = &context.execution else { return Ok(()) };
    let object = &parameters.current_object_engine_result;
    // The resolver gets the failure of what it requires when it reads that.
    select(pin!(object.resolution().wait()), required.create()).await;
    match object.resolution() {
        Value::Failed(failure) => Err(failure),
        Value::Ready(LazyResolutionResult::Null) => Err(Error::message("There is no object to resolve the field for")),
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
pub struct NodeResolverDispatcher {
    /// The executor of the module.
    resolver: Arc<dyn NodeResolverExecutor>,
    /// Of what the resolver executes.
    attribution: ExecutionAttribution,
}
impl NodeResolverDispatcher {
    /// Wraps `resolver`.
    pub fn new(resolver: Arc<dyn NodeResolverExecutor>) -> Self {
        Self { attribution: ExecutionAttribution::from_resolver(&resolver.metadata().name), resolver }
    }
    /// Describes the resolver for instrumentation and error reports.
    pub fn resolver_metadata(&self) -> &ResolverMetadata {
        self.resolver.metadata()
    }
    /// Whether the result depends on what is selected on the node.
    pub fn is_selective(&self) -> bool {
        self.resolver.is_selective()
    }
    /// Whether the resolver takes several ids in one call. Otherwise each id is resolved right away.
    pub fn is_batching(&self) -> bool {
        self.resolver.is_batching()
    }
    /// Resolves several nodes for one place, with the results in their order. Does not call the instrumentation.
    pub async fn resolve_all(
        &self,
        ids: impl Iterator<Item = &str>,
        selections: &Arc<dyn EngineSelectionSet>,
        context: &Context,
    ) -> Vec<Result<ObjectData, Error>> {
        let selectors: Vec<_> =
            ids.map(|id| NodeSelector { id: id.to_owned(), selections: selections.clone() }).collect();
        let context = match resolver_context(context, &self.attribution) {
            Ok(context) => context,
            Err(failure) => return selectors.iter().map(|_| Err(failure.clone())).collect(),
        };
        let loader = context.request.node_data_loader(&self.resolver);
        loader.load_all(selectors, &(context.clone() as Context)).await
    }
    /// Resolves the node with the global id `id`, with at least the fields in `selections`.
    pub fn resolve<'a>(
        &'a self,
        id: &'a str,
        selections: Arc<dyn EngineSelectionSet>,
        context: &'a Context,
    ) -> BoxFuture<'a, Result<ObjectData, Error>> {
        async move {
            let context = resolver_context(context, &self.attribution)?;
            let resolver = ResolverCall {
                metadata: self.resolver_metadata(),
                coordinate: None,
                path: None,
                operation_name: context.operation_name(),
            };
            let load = async {
                let loader = context.request.node_data_loader(&self.resolver);
                let selector = NodeSelector { id: id.to_owned(), selections };
                loader.load(selector, &(context.clone() as Context)).await.map(EngineValue::Object)
            };
            match context.request.instrumentation.around_resolver(resolver, load.boxed()).await? {
                EngineValue::Object(data) => Ok(data),
                other => {
                    Err(Error::message(format!("Expected the instrumentation to return an object, got {other:?}")))
                }
            }
        }
        .boxed()
    }
}
