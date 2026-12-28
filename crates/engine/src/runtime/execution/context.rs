//! The state of a request, and what module code can reach while the request executes.
//!
//! `RequestState` holds what every part of a request shares: the schemas, the registry of resolvers, the
//! settings and the caches of data loaders. `ExecutionParameters` (see `parameters`) refer to it from every
//! place of the execution. `EngineExecutionContextImpl` is the `EngineExecutionContext` that resolvers get:
//! the request state plus, once execution has started, the parameters of the place that it was made for.
//! `RuntimeEngine` is the way back from such a context into the engine, for selections that a resolver
//! executes itself.
use std::any::Any;
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering::SeqCst};
use std::sync::{Arc, Mutex, MutexGuard, OnceLock, PoisonError, Weak};

use apollo_compiler::Name;
use cortenql_errors::throwable::{IllegalStateException, Throwable};
use futures_util::future::{BoxFuture, FutureExt};
use tokio::sync::Notify;

use crate::api::batch_execution_context::{BatchExecutionContext, BatchSelector};
use crate::api::caller::Caller;
use crate::api::engine::Engine;
use crate::api::engine_execution_context::{EngineExecutionContext, ExecutionHandle, FieldExecutionScope};
use crate::api::engine_object_data::{
    EngineObjectData, GraphQLObjectType, NodeReference, RootFieldReference, SyncEngineObjectData,
};
use crate::api::engine_schema::{EngineSchema, FullSchema};
use crate::api::engine_selection_set::{EngineSelectionSet, EngineSelectionSetFactory};
use crate::api::error_reporter::ErrorReporter;
use crate::api::exceptions::SubqueryExecutionException;
use crate::api::execution_attribution::ExecutionAttribution;
use crate::api::execution_input::RequestContext;
use crate::api::field_resolver_executor::{FieldResolverExecutor, FieldSelector};
use crate::api::global_id_codec::GlobalIDCodec;
use crate::api::node_resolver_executor::{NodeResolverExecutor, NodeSelector};
use crate::api::options::{ResolveRootFieldReferenceOptions, ResolveSelectionSetOptions};
use crate::api::resolver_metadata::ResolverType;
use crate::api::result_path::ResultPath;
use crate::api::JsonMap;
use crate::dataloader::waits::{CallId, Waits};
use crate::runtime::execution::check_waits::CheckWaits;
use crate::runtime::execution::object_engine_result::ObjectEngineResult;
use crate::runtime::execution::parameters::{ExecutionParameters, PlanParameters};
use crate::runtime::execution::subscription::SubscriptionStep;
use crate::runtime::instrumentation::Instrumentation;
use crate::runtime::object_data::lazy::{LazyEngineObjectData, NodeEngineObjectDataImpl, ObjectRootFieldReference};
use crate::runtime::resolvers::dispatcher::DispatcherRegistry;
use crate::runtime::resolvers::loaders::{FieldDataLoader, NodeDataLoader};
use crate::runtime::select::project_owned_selections;

/// What all parts of a request share. Call `release` at the end of the request.
pub struct RequestState {
    /// The schema with everything in it. Resolvers work on this one.
    pub full_schema: FullSchema,
    /// The schema that the client of this request sees.
    pub scoped_schema: EngineSchema,
    /// The schema that the operation is executed against, normally the full one.
    pub active_schema: EngineSchema,
    /// The value that the service attached to the request for resolvers, if any.
    pub request_context: Option<RequestContext>,
    /// Makes the selection sets that resolvers see.
    pub selection_set_factory: Arc<dyn EngineSelectionSetFactory>,
    /// The resolvers and checkers of fields and nodes.
    pub dispatcher_registry: Arc<DispatcherRegistry>,
    /// The hooks around the request and what it does.
    pub instrumentation: Arc<dyn Instrumentation>,
    /// Gets the reports about selected fields that a resolver did not return.
    pub missing_field_reporter: Arc<dyn ErrorReporter>,
    /// Whether a selected field that a resolver did not return is an error of the response. It is reported
    /// either way.
    pub missing_field_errors_enabled: bool,
    /// Whether the client accepts parts of the result later. `Constants::can_deliver_in_parts` tells if there can be any.
    pub incremental_execution_enabled: bool,
    /// What to do with the subscription field, if this executes a subscription.
    pub subscription: Option<Arc<SubscriptionStep>>,
    /// The engine that executes this request, for operations within the operation.
    pub engine: Arc<dyn RuntimeEngine>,
    /// How many bytes the arguments of the operation can take together, where a variable counts for each use.
    pub max_argument_bytes: usize,
    /// Encodes and decodes global IDs.
    pub global_id_codec: Arc<dyn GlobalIDCodec>,
    /// The data loaders and results of this request.
    pub caches: RequestCaches,
    /// What a test wants to see or change.
    #[cfg(test)]
    pub probe: crate::runtime::execution::probe::Probe,
}

/// What a request remembers: its data loaders and its results. The default is empty.
#[derive(Default)]
pub struct RequestCaches {
    /// By the ID of the resolver.
    field_loaders: Mutex<HashMap<String, Arc<FieldDataLoader>>>,
    /// By the name of the node type.
    node_loaders: Mutex<HashMap<String, Arc<NodeDataLoader>>>,
    /// What the calls of all these loaders wait for.
    waits: Arc<Waits>,
    /// What waits for references to root fields.
    pub check_waits: Arc<CheckWaits>,
    /// How many bytes of arguments were copied into the variables of required selections, see `VariableSource::resolve`.
    pub copied_argument_bytes: AtomicUsize,
    /// How many operations resolvers started deep within others, see `ExecutionParameters::for_operation`.
    pub nested_operations: AtomicUsize,
    /// See `RequestState::query_result_of_references`.
    reference_results: Mutex<ReferenceResults>,
    /// All objects that fields are fetched into.
    results: Mutex<Vec<ObjectEngineResult>>,
    /// All references that were resolved, until the request ends.
    references: Mutex<Vec<LazyEngineObjectData>>,
    /// What owns the references that are used now, see `LazyEngineObjectData::in_request`. Another one after a mutation.
    reference_owner: Mutex<Arc<()>>,
    /// The references that others own, with the copies that are used now, by the address of the first.
    copied_references: Mutex<HashMap<usize, (LazyEngineObjectData, LazyEngineObjectData)>>,
    is_released: AtomicBool,
    /// See `RequestState::note_failure`.
    failure: Notify,
    /// The node resolvers as callers, by the name of the type.
    node_callers: Mutex<HashMap<Name, Arc<Caller>>>,
}

/// What references to root fields require of the query type, see `RequestState::query_result_of_references`.
#[derive(Default)]
struct ReferenceResults {
    /// By the address of the query result of the operation, and the path of the root field.
    results: HashMap<(usize, Vec<String>), ObjectEngineResult>,
    /// The address of the query result of the operation, by that of each result.
    operations: HashMap<usize, usize>,
}

impl RequestState {
    /// The loader that batches the calls of a field resolver in this request, created on first use. There is
    /// one per resolver.
    pub fn field_data_loader(&self, resolver: &Arc<dyn FieldResolverExecutor>) -> Arc<FieldDataLoader> {
        let mut loaders = lock(&self.caches.field_loaders);
        let loader = loaders.entry(resolver.resolver_id().to_owned());
        loader.or_insert_with(|| Arc::new(FieldDataLoader::new(resolver.clone(), self.caches.waits.clone()))).clone()
    }
    /// The loader that batches the calls of a node resolver in this request, created on first use. There is
    /// one per node type.
    pub fn node_data_loader(&self, resolver: &Arc<dyn NodeResolverExecutor>) -> Arc<NodeDataLoader> {
        let mut loaders = lock(&self.caches.node_loaders);
        let loader = loaders.entry(resolver.type_name().to_owned());
        loader.or_insert_with(|| Arc::new(NodeDataLoader::new(resolver.clone(), self.caches.waits.clone()))).clone()
    }

    /// The node resolver of a type as the caller of what it executes. `None` if the type has none.
    pub fn node_caller(&self, type_name: &Name) -> Option<Arc<Caller>> {
        let mut callers = lock(&self.caches.node_callers);
        if let Some(caller) = callers.get(type_name) {
            return Some(caller.clone());
        }
        let resolver = self.dispatcher_registry.node_resolver(type_name)?;
        let caller = Arc::new(resolver.resolver_metadata().caller(type_name, None));
        callers.insert(type_name.clone(), caller.clone());
        Some(caller)
    }

    /// Forgets what the data loaders and kept references have loaded, since a mutation may have changed it. Loads that are running go on,
    /// and those who wait for them get their results.
    pub fn forget_loaded(&self) {
        lock(&self.caches.field_loaders).clear();
        lock(&self.caches.node_loaders).clear();
        *lock(&self.caches.reference_owner) = Arc::default();
        lock(&self.caches.copied_references).clear();
    }

    /// Remembers a result so that `release` can clear it. Must be called for every object that fields are
    /// fetched into.
    ///
    /// Also for one that is below another: if the request ends while its field is being resolved, nothing
    /// refers to it from above, but it can refer to itself already.
    pub fn add_result(&self, result: &ObjectEngineResult) {
        lock(&self.caches.results).push(result.clone());
    }
    /// Where the root field at this path is resolved, with what it requires, if a reference in an operation with this
    /// query result leads to it.
    ///
    /// Not into `parent`. What the operation has loaded there can lack fields that the root field needs, since the
    /// operation does not know about it. And a batch can wait for the reference, while the root field waits for that
    /// batch. The references to one root field share a result, so that a list of them does not load everything again.
    /// So `parent` can also be a result from here.
    pub fn query_result_of_references(&self, parent: &ObjectEngineResult, path: &[String]) -> ObjectEngineResult {
        let ReferenceResults { results, operations } = &mut *lock(&self.caches.reference_results);
        let operation = operations.get(&parent.address()).copied().unwrap_or_else(|| parent.address());
        let new = || {
            let result = ObjectEngineResult::new(parent.object_type().clone());
            self.add_result(&result);
            operations.insert(result.address(), operation);
            result
        };
        results.entry((operation, path.to_vec())).or_insert_with(new).clone()
    }
    /// Remembers a reference so that `release` can clear it. Must be called for every one that is resolved.
    ///
    /// A reference that is resolved after the request ended is cleared right away.
    pub fn add_reference(&self, reference: LazyEngineObjectData) {
        lock(&self.caches.references).push(reference);
        if self.is_released() {
            self.clear_references();
        }
    }
    /// See `LazyEngineObjectData::in_request`.
    pub fn reference_owner(&self) -> Weak<()> {
        Arc::downgrade(&lock(&self.caches.reference_owner))
    }
    /// The copy of the reference that this request uses. All places with the reference get the same one.
    pub fn copy_of(&self, reference: LazyEngineObjectData) -> LazyEngineObjectData {
        let mut copies = lock(&self.caches.copied_references);
        let copy = || {
            let copy = reference.copy().in_request(self);
            (reference.clone(), copy)
        };
        copies.entry(reference.address()).or_insert_with(copy).1.clone()
    }
    /// Whether the request ended. What a reference is resolved to after that has to be cleared by the one who
    /// stores it.
    pub fn is_released(&self) -> bool {
        self.caches.is_released.load(SeqCst)
    }
    fn clear_references(&self) {
        let references = std::mem::take(&mut *lock(&self.caches.references));
        references.iter().for_each(LazyEngineObjectData::clear);
    }
    /// Tells that something failed or turned out to be null, so that a part of the response may be null whatever the
    /// fields below it are. The response is then completed without a wait for all fields.
    pub fn note_failure(&self) {
        self.caches.failure.notify_one();
    }
    /// Done when `note_failure` was called, also if that was before this.
    pub async fn first_failure(&self) {
        self.caches.failure.notified().await;
    }
    /// Clears the results and references and drops the data loaders. Must be called at the end of a request.
    ///
    /// Results can refer to the request: through a `@parent` field, or if a resolver returned something that
    /// has its context. Without this, such a cycle would never be freed.
    pub fn release(&self) {
        let results = std::mem::take(&mut *lock(&self.caches.results));
        results.iter().for_each(ObjectEngineResult::clear);
        self.caches.is_released.store(true, SeqCst);
        self.clear_references();
        self.forget_loaded();
        *lock(&self.caches.reference_results) = ReferenceResults::default();
    }
}

/// Releases the request when dropped, so also if the request is cancelled.
pub(crate) struct Release(pub Arc<RequestState>);
impl Drop for Release {
    fn drop(&mut self) {
        self.0.release();
    }
}

/// Locks even if another thread panicked while it held the lock.
fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

/// What the runtime needs from its engine, in addition to the public interface. Upstream:
/// `SubqueryInstrumentationEngine` and `SelectionSetCompletionEngine`.
pub trait RuntimeEngine: Send + Sync {
    /// The same engine, as module code sees it.
    fn as_engine(&self) -> &Arc<dyn Engine>;

    /// Executes selections on a root type for a resolver at `parameters`, and waits for all their fields.
    fn resolve_selection_set<'a>(
        &'a self,
        parameters: &'a Arc<ExecutionParameters>,
        selection_set: &'a Arc<dyn EngineSelectionSet>,
        options: ResolveSelectionSetOptions,
    ) -> BoxFuture<'a, Result<Arc<dyn SyncEngineObjectData>, Throwable>>;

    /// Resolves the object at a path of fields from the query type. Gives what its resolver returned, or
    /// `None` for null. The selections are only passed to that resolver; they are not resolved.
    fn resolve_root_field_reference<'a>(
        &'a self,
        parameters: &'a Arc<ExecutionParameters>,
        root_field_path: &'a [String],
        arguments: &'a JsonMap,
        selection_set: &'a Arc<dyn EngineSelectionSet>,
        options: ResolveRootFieldReferenceOptions,
    ) -> BoxFuture<'a, Result<Option<Arc<dyn EngineObjectData>>, Throwable>>;
}

/// The `EngineExecutionContext` of this engine.
///
/// Upstream has a wrapper that adds the inputs of a batch. Here these are an optional part of the same
/// context. Cheap to clone.
#[derive(Clone)]
pub struct EngineExecutionContextImpl {
    /// The request that this context belongs to.
    pub request: Arc<RequestState>,
    /// The place of the execution that this context is for. `None` before execution starts; then the
    /// methods that execute selections fail.
    pub execution: Option<Arc<ExecutionParameters>>,
    /// The resolver that uses this context. References that it creates remember it.
    pub current_resolver: Option<Arc<Caller>>,
    /// The field that this context is for, if any.
    pub field_path: Option<ResultPath>,
    /// Set for the context of a batch: the contexts of its inputs.
    batch: Option<Arc<BatchContexts>>,
    /// The call of the resolver that has this context, once it is made.
    call: OnceLock<CallId>,
    /// The scope that was set, or else the one of the parameters, computed when first asked for.
    field_scope: OnceLock<FieldExecutionScope>,
}

/// The contexts that the inputs of a batch came from.
#[derive(Default)]
pub struct BatchContexts {
    /// The context of each input of a field resolver.
    pub fields: HashMap<Arc<FieldSelector>, Arc<dyn EngineExecutionContext>>,
    /// The context of each input of a node resolver.
    pub nodes: HashMap<NodeSelector, Arc<dyn EngineExecutionContext>>,
}

impl EngineExecutionContextImpl {
    /// A context for a request whose execution has not started.
    pub fn new(request: Arc<RequestState>) -> Self {
        Self {
            request,
            execution: None,
            current_resolver: None,
            field_path: None,
            batch: None,
            call: OnceLock::new(),
            field_scope: OnceLock::new(),
        }
    }
    /// A context for the place of the execution that `parameters` describe.
    pub fn for_execution(parameters: Arc<ExecutionParameters>) -> Self {
        Self { execution: Some(parameters.clone()), ..Self::new(parameters.request.clone()) }
    }
    /// The implementation behind a context. Fails for a context that is not from this engine.
    pub fn of(context: &Arc<dyn EngineExecutionContext>) -> Result<&Self, Throwable> {
        let context: &dyn Any = &**context;
        context.downcast_ref().ok_or_else(|| {
            IllegalStateException("The EngineExecutionContext does not belong to this engine".into()).into()
        })
    }

    /// Sets the resolver that uses this context.
    #[must_use]
    pub fn with_resolver(mut self, resolver: Arc<Caller>) -> Self {
        self.current_resolver = Some(resolver);
        self
    }
    /// Replaces the scope that the parameters would give.
    #[must_use]
    pub fn with_field_scope(mut self, field_scope: FieldExecutionScope) -> Self {
        self.field_scope = OnceLock::from(field_scope);
        self
    }
    /// Changes what kind of work the context stands for, and keeps the rest of its scope.
    #[must_use]
    pub fn with_attribution(self, attribution: ExecutionAttribution) -> Self {
        let field_scope = FieldExecutionScope { attribution, ..self.field_scope().clone() };
        self.with_field_scope(field_scope)
    }
    /// A context for a call that resolves a batch. `contexts` are those of its inputs.
    ///
    /// The inputs can be from different fields, so nothing here may be specific to one of them: the result
    /// has no resolver or field path, and a default scope.
    #[must_use]
    pub fn for_batch(&self, contexts: BatchContexts) -> Self {
        let batch = Self { execution: self.execution.clone(), ..Self::new(self.request.clone()) };
        Self { batch: Some(Arc::new(contexts)), ..batch.with_field_scope(FieldExecutionScope::default()) }
    }

    /// Whether this is in a part of the request that can be cancelled alone.
    pub(crate) fn is_in_part(&self) -> bool {
        self.execution.as_ref().is_some_and(|execution| execution.scope().of_request().is_some())
    }
    /// The same context, but what it executes goes on if the part of the request that it is from is cancelled.
    #[must_use]
    pub fn outside_of_part(mut self) -> Self {
        if let Some(scope) = self.execution.as_ref().and_then(|execution| execution.scope().of_request()) {
            self.execution = self.execution.map(|execution| execution.in_scope(scope));
        }
        self
    }

    /// Tells which call this context was given to. What its resolver executes is for that call.
    pub(crate) fn set_call(&self, call: CallId) {
        let _ = self.call.set(call);
    }

    /// The name of the operation of the client, if it has one. `None` before execution starts.
    pub fn operation_name(&self) -> Option<&str> {
        self.execution.as_ref()?.constants.operation.operation_name.as_deref()
    }

    /// The parameters of the execution. Fails with a `SubqueryExecutionException` before execution starts.
    pub fn require_execution(&self) -> Result<&Arc<ExecutionParameters>, Throwable> {
        self.execution.as_ref().ok_or_else(|| SubqueryExecutionException::invalid_execution_handle().into())
    }
    /// The same parameters for what the resolver itself executes, which is for its call.
    fn own_execution(&self) -> Result<Arc<ExecutionParameters>, Throwable> {
        let execution = self.require_execution()?;
        let Some(call) = self.call.get() else { return Ok(execution.clone()) };
        Ok(execution.with_plan(PlanParameters { for_call: Some(*call), ..PlanParameters::clone(&execution.plan) }))
    }

    /// Resolves the object at a path of fields from the query type, with the attribution of this context.
    /// See `RuntimeEngine::resolve_root_field_reference`. Fails before execution starts.
    pub async fn resolve_root_field_reference(
        &self,
        root_field_path: &[String],
        arguments: &JsonMap,
        selection_set: &Arc<dyn EngineSelectionSet>,
        caller: Option<Arc<Caller>>,
    ) -> Result<Option<Arc<dyn EngineObjectData>>, Throwable> {
        let parameters = self.own_execution()?;
        let attribution = self.field_scope().attribution.clone();
        let options = ResolveRootFieldReferenceOptions { attribution, caller };
        let engine = &self.request.engine;
        counted(engine.resolve_root_field_reference(&parameters, root_field_path, arguments, selection_set, options))
            .await
    }
}

/// Counts the operations within operations in the metric `cortenql.subquery.execution`, by whether they
/// succeeded.
async fn counted<T>(operation: BoxFuture<'_, Result<T, Throwable>>) -> Result<T, Throwable> {
    let result = operation.await;
    metrics::counter!("cortenql.subquery.execution", "success" => result.is_ok().to_string()).increment(1);
    result
}

impl EngineExecutionContext for EngineExecutionContextImpl {
    fn full_schema(&self) -> &FullSchema {
        &self.request.full_schema
    }
    fn scoped_schema(&self) -> &EngineSchema {
        &self.request.scoped_schema
    }
    fn active_schema(&self) -> &EngineSchema {
        &self.request.active_schema
    }
    fn engine_selection_set_factory(&self) -> &Arc<dyn EngineSelectionSetFactory> {
        &self.request.selection_set_factory
    }
    fn global_id_codec(&self) -> &Arc<dyn GlobalIDCodec> {
        &self.request.global_id_codec
    }
    fn request_context(&self) -> Option<&RequestContext> {
        self.request.request_context.as_ref()
    }
    fn engine(&self) -> &Arc<dyn Engine> {
        self.request.engine.as_engine()
    }
    fn execution_handle(&self) -> Option<Arc<dyn ExecutionHandle>> {
        Some(self.own_execution().ok()? as Arc<dyn ExecutionHandle>)
    }
    fn field_scope(&self) -> &FieldExecutionScope {
        let scope = || self.execution.as_ref().map(|parameters| parameters.field_scope()).unwrap_or_default();
        self.field_scope.get_or_init(scope)
    }

    fn resolve_selection_set<'a>(
        &'a self,
        selection_set: &'a Arc<dyn EngineSelectionSet>,
        options: ResolveSelectionSetOptions,
    ) -> BoxFuture<'a, Result<Arc<dyn SyncEngineObjectData>, Throwable>> {
        async move {
            let parameters = self.own_execution()?;
            let options = ResolveSelectionSetOptions { attribution: self.field_scope().attribution.clone(), ..options };
            counted(self.request.engine.resolve_selection_set(&parameters, selection_set, options)).await
        }
        .boxed()
    }

    fn project_owned_selections(
        &self,
        selection_set: &Arc<dyn EngineSelectionSet>,
        resolver_type: ResolverType,
    ) -> Result<Arc<dyn EngineSelectionSet>, Throwable> {
        project_owned_selections(selection_set, &self.request.dispatcher_registry, resolver_type)
    }

    fn create_node_reference(&self, id: &str, object_type: &GraphQLObjectType) -> Arc<dyn NodeReference> {
        let registry = self.request.dispatcher_registry.clone();
        Arc::new(NodeEngineObjectDataImpl::new(id, object_type.clone(), registry, self.current_resolver.clone()))
    }

    fn create_root_field_reference(
        &self,
        root_field_path: Vec<String>,
        object_type: &GraphQLObjectType,
        args: JsonMap,
    ) -> Arc<dyn RootFieldReference> {
        let caller = self.current_resolver.clone();
        Arc::new(ObjectRootFieldReference::new(root_field_path, object_type.clone(), args, caller))
    }

    fn as_batch(&self) -> Option<&dyn BatchExecutionContext> {
        self.batch.is_some().then_some(self)
    }
}

impl BatchExecutionContext for EngineExecutionContextImpl {
    fn invocation_context_for(
        &self,
        selector: BatchSelector<'_>,
    ) -> Result<Arc<dyn EngineExecutionContext>, Throwable> {
        let context = self.batch.as_ref().and_then(|batch| match selector {
            // An `Arc` is looked up by what is in it.
            BatchSelector::Field(selector) => batch.fields.get(selector),
            BatchSelector::Node(selector) => batch.nodes.get(selector),
        });
        context
            .cloned()
            .ok_or_else(|| IllegalStateException("No invocation context was captured for the selector".into()).into())
    }
}
