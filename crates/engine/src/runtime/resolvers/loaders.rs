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
use futures_util::future::{join, select, BoxFuture, FutureExt};

use crate::api::engine_execution_context::EngineExecutionContext;
use crate::api::engine_object_data::EngineObjectData;
use crate::api::engine_selection_set::EngineSelectionSet;
use crate::api::engine_value::EngineValue;
use crate::api::execution_attribution::ExecutionAttribution;
use crate::api::field_resolver_executor::{FieldResolverExecutor, FieldSelector};
use crate::api::node_resolver_executor::{NodeResolverExecutor, NodeSelector};
use crate::api::required_selection_set::RequiredSelectionSet;
use crate::api::selection_set_variable::SelectionSetVariable;
use crate::api::variable_definitions::VariableFromArgumentDefinitions;
use crate::api::variables_resolver::from_selection_set_variables;
use crate::dataloader::loader::{BatchLoader, CallId, DataLoader, Loaded};
use crate::runtime::execution::context::{BatchContexts, StandardExecutionContext};
use crate::runtime::execution::demand::PlannedResolver;
use crate::runtime::execution::internal_error;
use crate::runtime::execution::requirement::{getter, Requirement, RequiringPlace};
use crate::runtime::instrumentation::ResolverCall;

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
            let own = StandardExecutionContext::of(context)?;
            if own.require_place()?.operation.scope.of_request().is_some() {
                *context = Arc::new(own.clone().outside_of_part());
            }
        }
        let _ = StandardExecutionContext::of(context)?.call.set(call);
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
    let context = StandardExecutionContext::of(&first)?.for_batch(contexts);
    let _ = context.call.set(call);
    Ok((keys, Arc::new(context)))
}

/// The call whose resolver executes the selections that this context is in.
fn caller(context: &Context) -> Option<CallId> {
    StandardExecutionContext::of(context).ok()?.place.as_ref()?.operation.for_call
}

/// Calls `batch_resolve` of a field resolver for the selectors of one batch.
struct FieldBatchLoader {
    resolver: Arc<dyn FieldResolverExecutor>,
}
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
            let (selectors, context) = batch_context(batch, call, self.resolver.is_batching(), contexts)?;
            self.resolver.batch_resolve(&selectors, &context).await
        }
        .boxed()
    }
    fn is_batching(&self) -> bool {
        self.resolver.is_batching()
    }
    fn caller(&self, context: &Context) -> Option<CallId> {
        caller(context)
    }
    /// How many operations the field is within. The batch waits for the required data of all its items. If a resolver
    /// needs an operation for that, and the operation needs this field too, both would wait for each other in one batch.
    fn group(&self, context: &Context) -> usize {
        StandardExecutionContext::of(context).map_or(0, StandardExecutionContext::operation_depth)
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
        Self { resolver_id, loader: DataLoader::new(FieldBatchLoader { resolver }) }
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
pub struct NodeDataLoader {
    loader: DataLoader<NodeBatchLoader>,
}
impl NodeDataLoader {
    /// Creates the loader of `resolver`. Its cache lives as long as the loader, so use one per request.
    pub fn new(resolver: Arc<dyn NodeResolverExecutor>) -> Self {
        Self { loader: DataLoader::new(NodeBatchLoader { resolver }) }
    }
    /// Resolves one node, in a batch with the other loads that are made before all tasks wait.
    ///
    /// `Err` is the failure of the resolver, or of the batch that the node was in. Also fails if the
    /// resolver returned no result for the selector.
    pub async fn load(&self, selector: NodeSelector, context: &Context) -> Result<ObjectData, Error> {
        let id = selector.id.clone();
        let result = self.loader.load(selector, context.clone()).await?;
        result.unwrap_or_else(|| Err(Error::message(format!("Received null NodeDataLoader value for node ID: {id}"))))
    }
}

/// The context for a resolver. What it executes is attributed to it.
fn resolver_context(
    context: &Context,
    attribution: &ExecutionAttribution,
) -> Result<Arc<StandardExecutionContext>, Error> {
    Ok(Arc::new(StandardExecutionContext::of(context)?.clone().with_attribution(attribution.clone())))
}

/// Runs the resolver of a field through the loader of the request, and the instrumentation around it.
pub struct FieldResolverDispatcher {
    /// The executor of the module.
    pub resolver: Arc<dyn FieldResolverExecutor>,
    /// Of what the resolver executes.
    attribution: ExecutionAttribution,
    /// What the resolver requires on its parent, with variables from arguments added.
    pub object_selection_set: Option<Arc<RequiredSelectionSet>>,
    /// What the resolver requires on the query type, with variables from arguments added.
    pub query_selection_set: Option<Arc<RequiredSelectionSet>>,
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
    let others = required.variables_resolvers.iter();
    let mut resolvers: Vec<_> =
        others.filter(|resolver| !resolver.variable_names().iter().any(provides_argument)).cloned().collect();
    let variables = arguments.variables.iter().map(|(name, path)| SelectionSetVariable::from_argument(name, path));
    let variables: Vec<_> = variables.collect();
    let selections = &required.selections;
    let attribution = required.attribution.as_ref();
    resolvers.extend(from_selection_set_variables(Some(selections), Some(selections), &variables, false, attribution)?);
    let adapted = RequiredSelectionSet::new(selections.clone(), resolvers, required.for_checker)?
        .with_attribution(attribution.cloned());
    Ok(Arc::new(adapted))
}

impl FieldResolverDispatcher {
    /// Runs the resolver for one field of one object and returns its value.
    ///
    /// `selections` is what the operation selects on the field, or `None` if its type has no fields. What the resolver
    /// requires is only read if the resolver asks for it. `Err` is the failure of the resolver or of the machinery
    /// around it.
    pub async fn resolve(
        &self,
        place: &Arc<RequiringPlace>,
        required: &PlannedResolver,
        selections: Option<Arc<dyn EngineSelectionSet>>,
    ) -> Result<EngineValue, Error> {
        if self.resolver.is_batching() {
            join_batch(place, required).await?;
        }
        let context = Arc::new(place.context.clone().with_attribution(self.attribution.clone()));
        let resolver = ResolverCall {
            metadata: self.resolver.metadata(),
            coordinate: required.caller.coordinate(),
            path: context.field_path.as_ref(),
            operation_name: context.operation_name(),
        };
        let selector = FieldSelector {
            arguments: place.arguments.clone(),
            selections,
            sync_object_value_getter: getter(required.object.as_ref(), place, OBJECT_VALUE_MESSAGE),
            sync_query_value_getter: getter(required.query.as_ref(), place, QUERY_VALUE_MESSAGE),
        };
        let load = async {
            let loader = context.request.field_data_loader(&self.resolver);
            loader.load(Arc::new(selector), &(context.clone() as Context)).await
        };
        context.request.instrumentation.around_resolver(resolver, load.boxed()).await
    }
}

const OBJECT_VALUE_MESSAGE: &str =
    "add it to @Resolver's objectValueFragment before accessing it via Context.objectValue";
const QUERY_VALUE_MESSAGE: &str = "add it to @Resolver's queryValueFragment before accessing it via Context.queryValue";

/// Waits until the field can be in a batch with others. The batch waits for the required data of all its items, so an item
/// must not be in it if its data can need another item.
///
/// The resolver gets a failure of what it requires when it reads that. This only fails if there is no object. Nobody
/// sees the field then, and reading the object would fail for the whole batch.
async fn join_batch(place: &Arc<RequiringPlace>, required: &PlannedResolver) -> Result<(), Error> {
    let read = |required: Option<&Requirement>| {
        let required = required.cloned();
        async move {
            if let Some(required) = required {
                let _ = required.read(place, "").await;
            }
        }
    };
    if place.context.operation_depth() > 0 {
        // A resolver or the root field behind a reference waits for this field. The data of another item can need what
        // that gives, and must not hold up this item then.
        join(read(required.object.as_ref()), read(required.query.as_ref())).await;
    }
    if required.object.is_none() {
        return Ok(());
    }
    // The `id` of a node is known before the node is loaded, and a resolver that only needs that should not wait for the
    // node. Any other needs the object, which can need another item of the batch, for its access check for example.
    select(pin!(place.object.source()), pin!(read(required.object.as_ref()))).await;
    match place.object.loaded_source() {
        Some(Err(failure)) => Err(failure.clone()),
        Some(Ok(EngineValue::Null)) => Err(Error::message("There is no object to resolve the field for")),
        _ => Ok(()),
    }
}

/// Runs the resolver of a node type through the loader of the request, and the instrumentation around it.
pub struct NodeResolverDispatcher {
    /// The executor of the module.
    pub resolver: Arc<dyn NodeResolverExecutor>,
    /// Of what the resolver executes.
    attribution: ExecutionAttribution,
}
impl NodeResolverDispatcher {
    /// Wraps `resolver`.
    pub fn new(resolver: Arc<dyn NodeResolverExecutor>) -> Self {
        Self { attribution: ExecutionAttribution::from_resolver(&resolver.metadata().name), resolver }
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
                metadata: self.resolver.metadata(),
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
