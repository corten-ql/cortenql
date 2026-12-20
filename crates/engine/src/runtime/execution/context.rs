//! The state of a request, and what tenant code can reach while the request executes.
//!
//! `RequestState` holds what every part of a request shares: the schemas, the registry of resolvers, the
//! settings and the caches of data loaders. `ExecutionParameters` (see `parameters`) refer to it from every
//! place of the execution. `EngineExecutionContextImpl` is the `EngineExecutionContext` that resolvers get:
//! the request state plus, once execution has started, the parameters of the place that it was made for.
//! `RuntimeEngine` is the way back from such a context into the engine, for selections that a resolver
//! executes itself.
use std::any::Any;
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering::SeqCst};
use std::sync::{Arc, Mutex, MutexGuard, OnceLock, PoisonError};

use cortenql_errors::throwable::{IllegalStateException, Throwable};
use futures_util::future::{BoxFuture, FutureExt};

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
use crate::api::execution_result::ExecutionResult;
use crate::api::field_resolver_executor::{FieldResolverExecutor, FieldSelector};
use crate::api::global_id_codec::GlobalIDCodec;
use crate::api::node_resolver_executor::{NodeResolverExecutor, NodeSelector};
use crate::api::options::{CompleteSelectionSetOptions, ResolveRootFieldReferenceOptions, ResolveSelectionSetOptions};
use crate::api::required_selection_set::RequiredSelectionSet;
use crate::api::resolver_instrumentation::{CortenQLResolverInstrumentation, ResolverInstrumentationContext};
use crate::api::resolver_metadata::ResolverType;
use crate::api::result_path::ResultPath;
use crate::api::JsonMap;
use crate::runtime::execution::object_engine_result::ObjectEngineResult;
use crate::runtime::execution::parameters::ExecutionParameters;
use crate::runtime::instrumentation::engine_object_data::InstrumentedEngineObjectData;
use crate::runtime::mat::MatSettings;
use crate::runtime::object_data::lazy::{LazyEngineObjectData, NodeEngineObjectDataImpl, ObjectRootFieldReference};
use crate::runtime::resolvers::dispatcher::DispatcherRegistry;
use crate::runtime::resolvers::loaders::{FieldDataLoader, NodeDataLoader};
use crate::runtime::resolvers::resolver_data_fetcher::TenantNameResolver;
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
    /// Observes the calls of resolvers.
    pub resolver_instrumentation: Arc<dyn CortenQLResolverInstrumentation>,
    /// Finds the tenant that owns a field.
    pub tenant_name_resolver: Arc<dyn TenantNameResolver>,
    /// Turns off the rule that a field only keeps the child plans that were made for it. See `CollectContext`.
    pub field_rss_origin_filtering_kill_switch_enabled: bool,
    /// Lets `@bypassPolicyCheck` in a query turn off access checks. Off unless a migration needs it.
    pub bypass_policy_check_directive_enabled: bool,
    /// Gets the reports about selected fields that a resolver did not return.
    pub missing_field_reporter: Arc<dyn ErrorReporter>,
    /// Whether a selected field that a resolver did not return is an error of the response. It is reported
    /// either way.
    pub missing_field_errors_enabled: bool,
    /// Whether the client accepts parts of the result later.
    pub incremental_execution_enabled: bool,
    /// Which resolvers can be run again when more of their fields are needed.
    pub mat: MatSettings,
    /// The engine that executes this request, for operations within the operation.
    pub engine: Arc<dyn RuntimeEngine>,
    /// Encodes and decodes global IDs.
    pub global_id_codec: Arc<dyn GlobalIDCodec>,
    /// The data loaders and results of this request.
    pub caches: RequestCaches,
}

/// What a request remembers: its data loaders and its results. The default is empty.
#[derive(Default)]
pub struct RequestCaches {
    /// By resolver ID and by how deep the resolver is in runs that repeat it.
    field_loaders: Mutex<HashMap<(String, usize), Arc<FieldDataLoader>>>,
    /// By the name of the node type.
    node_loaders: Mutex<HashMap<String, Arc<NodeDataLoader>>>,
    /// All objects that fields are fetched into.
    results: Mutex<Vec<ObjectEngineResult>>,
    /// All references that were resolved. A fork shares them with its request.
    references: Arc<References>,
    /// Whether this is a fork. It ends before its request does, which may still read the references.
    is_fork: bool,
}

/// The references that a request and its forks resolved, until the request ends.
#[derive(Default)]
struct References {
    resolved: Mutex<Vec<LazyEngineObjectData>>,
    is_released: AtomicBool,
}

impl RequestState {
    /// The same request without what it remembers: the copy has its own data loaders and results.
    pub(crate) fn fork(&self) -> Self {
        Self {
            full_schema: self.full_schema.clone(),
            scoped_schema: self.scoped_schema.clone(),
            active_schema: self.active_schema.clone(),
            request_context: self.request_context.clone(),
            selection_set_factory: self.selection_set_factory.clone(),
            dispatcher_registry: self.dispatcher_registry.clone(),
            resolver_instrumentation: self.resolver_instrumentation.clone(),
            tenant_name_resolver: self.tenant_name_resolver.clone(),
            field_rss_origin_filtering_kill_switch_enabled: self.field_rss_origin_filtering_kill_switch_enabled,
            bypass_policy_check_directive_enabled: self.bypass_policy_check_directive_enabled,
            missing_field_reporter: self.missing_field_reporter.clone(),
            missing_field_errors_enabled: self.missing_field_errors_enabled,
            incremental_execution_enabled: self.incremental_execution_enabled,
            mat: self.mat.clone(),
            engine: self.engine.clone(),
            global_id_codec: self.global_id_codec.clone(),
            caches: RequestCaches {
                references: self.caches.references.clone(),
                is_fork: true,
                ..RequestCaches::default()
            },
        }
    }

    /// The loader that batches the calls of a field resolver in this request, created on first use.
    ///
    /// There is one per resolver and `mat_batch_depth`. A resolver that is run again needs another loader,
    /// since the first may be waiting for it.
    pub fn field_data_loader(
        &self,
        resolver: &Arc<dyn FieldResolverExecutor>,
        mat_batch_depth: usize,
    ) -> Arc<FieldDataLoader> {
        let mut loaders = lock(&self.caches.field_loaders);
        let loader = loaders.entry((resolver.resolver_id().to_owned(), mat_batch_depth));
        loader.or_insert_with(|| Arc::new(FieldDataLoader::new(resolver.clone()))).clone()
    }
    /// The loader that batches the calls of a node resolver in this request, created on first use. There is
    /// one per node type.
    pub fn node_data_loader(&self, resolver: &Arc<dyn NodeResolverExecutor>) -> Arc<NodeDataLoader> {
        let mut loaders = lock(&self.caches.node_loaders);
        let loader = loaders.entry(resolver.type_name().to_owned());
        loader.or_insert_with(|| Arc::new(NodeDataLoader::new(resolver.clone()))).clone()
    }

    /// Remembers a result so that `release` can clear it. Must be called for every object that fields are
    /// fetched into.
    ///
    /// Also for one that is below another: if the request ends while its field is being resolved, nothing
    /// refers to it from above, but it can refer to itself already.
    pub fn add_result(&self, result: &ObjectEngineResult) {
        lock(&self.caches.results).push(result.clone());
    }
    /// Remembers a reference so that `release` can clear it. Must be called for every one that is resolved.
    ///
    /// A reference that is resolved after the request ended is cleared right away.
    pub fn add_reference(&self, reference: LazyEngineObjectData) {
        lock(&self.caches.references.resolved).push(reference);
        if self.is_released() {
            self.clear_references();
        }
    }
    /// Whether the request ended. What a reference is resolved to after that has to be cleared by the one who
    /// stores it.
    pub fn is_released(&self) -> bool {
        self.caches.references.is_released.load(SeqCst)
    }
    fn clear_references(&self) {
        let references = std::mem::take(&mut *lock(&self.caches.references.resolved));
        references.iter().for_each(LazyEngineObjectData::clear);
    }
    /// Clears the results and references and drops the data loaders. Must be called at the end of a request.
    ///
    /// Results can refer to the request: through a `@parent` field, or if a resolver returned something that
    /// has its context. Without this, such a cycle would never be freed.
    pub fn release(&self) {
        let results = std::mem::take(&mut *lock(&self.caches.results));
        results.iter().for_each(ObjectEngineResult::clear);
        if !self.caches.is_fork {
            self.caches.references.is_released.store(true, SeqCst);
            self.clear_references();
        }
        lock(&self.caches.field_loaders).clear();
        lock(&self.caches.node_loaders).clear();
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
    /// The same engine, as tenant code sees it.
    fn as_engine(&self) -> &Arc<dyn Engine>;

    /// Executes selections on a root type for a resolver at `parameters`, and waits for all their fields.
    /// `instrumentation` observes what the resolver reads from the result.
    fn resolve_selection_set<'a>(
        &'a self,
        parameters: &'a Arc<ExecutionParameters>,
        selection_set: &'a Arc<dyn EngineSelectionSet>,
        options: ResolveSelectionSetOptions,
        instrumentation: Option<&'a ResolverInstrumentationContext>,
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

    /// Completes selections that are being resolved already, on `target` or on the current object if there
    /// is none. `arguments` are those of the field, for the variables of the selections.
    fn complete_selection_set<'a>(
        &'a self,
        parameters: &'a Arc<ExecutionParameters>,
        selection_set: &'a Arc<RequiredSelectionSet>,
        target: Option<ObjectEngineResult>,
        arguments: &'a JsonMap,
        options: CompleteSelectionSetOptions,
    ) -> BoxFuture<'a, Result<ExecutionResult, Throwable>>;
}

/// The `EngineExecutionContext` of this engine.
///
/// Upstream has wrappers that add instrumentation or the inputs of a batch. Here these are optional
/// parts of the same context. Cheap to clone.
#[derive(Clone)]
pub struct EngineExecutionContextImpl {
    /// The request that this context belongs to.
    pub request: Arc<RequestState>,
    /// The place of the execution that this context is for. `None` before execution starts; then the
    /// methods that execute selections fail.
    pub execution: Option<Arc<ExecutionParameters>>,
    /// The resolver that uses this context. References that it creates remember it.
    pub current_resolver: Option<Caller>,
    /// The field that this context is for, if any.
    pub field_path: Option<ResultPath>,
    /// Observes the selections that a resolver makes through this context.
    instrumentation: Option<ResolverInstrumentationContext>,
    /// Set for the context of a batch: the contexts of its inputs.
    batch: Option<Arc<BatchContexts>>,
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
            instrumentation: None,
            batch: None,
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
    pub fn with_resolver(mut self, resolver: Caller) -> Self {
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
    /// Makes `instrumentation` observe the selections that are resolved through this context.
    #[must_use]
    pub fn with_instrumentation(mut self, instrumentation: ResolverInstrumentationContext) -> Self {
        self.instrumentation = Some(instrumentation);
        self
    }
    /// A context for a call that resolves a batch. `contexts` are those of its inputs.
    ///
    /// The inputs can be from different fields, so nothing here may be specific to one of them: the result
    /// has no resolver, field path or instrumentation, and a default scope.
    #[must_use]
    pub fn for_batch(&self, contexts: BatchContexts) -> Self {
        let batch = Self { execution: self.execution.clone(), ..Self::new(self.request.clone()) };
        Self { batch: Some(Arc::new(contexts)), ..batch.with_field_scope(FieldExecutionScope::default()) }
    }

    /// The loader of a field resolver for the place that this context is at. See
    /// `RequestState::field_data_loader`.
    pub fn field_data_loader(&self, resolver: &Arc<dyn FieldResolverExecutor>) -> Arc<FieldDataLoader> {
        let depth = self.execution.as_ref().map_or(0, |parameters| parameters.mat_batch_depth);
        self.request.field_data_loader(resolver, depth)
    }

    /// The parameters of the execution. Fails with a `SubqueryExecutionException` before execution starts.
    pub fn require_execution(&self) -> Result<&Arc<ExecutionParameters>, Throwable> {
        self.execution.as_ref().ok_or_else(|| SubqueryExecutionException::invalid_execution_handle().into())
    }

    /// Resolves the object at a path of fields from the query type, with the attribution of this context.
    /// See `RuntimeEngine::resolve_root_field_reference`. Fails before execution starts.
    pub async fn resolve_root_field_reference(
        &self,
        root_field_path: &[String],
        arguments: &JsonMap,
        selection_set: &Arc<dyn EngineSelectionSet>,
        caller: Option<Caller>,
    ) -> Result<Option<Arc<dyn EngineObjectData>>, Throwable> {
        let parameters = self.require_execution()?;
        let attribution = self.field_scope().attribution.clone();
        let options = ResolveRootFieldReferenceOptions { attribution, caller };
        let engine = &self.request.engine;
        counted(engine.resolve_root_field_reference(parameters, root_field_path, arguments, selection_set, options))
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
        self.execution.clone().map(|parameters| parameters as Arc<dyn ExecutionHandle>)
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
            let parameters = self.require_execution()?;
            let options = ResolveSelectionSetOptions { attribution: self.field_scope().attribution.clone(), ..options };
            let instrumentation = self.instrumentation.as_ref();
            let engine = &self.request.engine;
            let data = engine.resolve_selection_set(parameters, selection_set, options, instrumentation);
            let data = counted(data).await?;
            Ok(match instrumentation {
                Some(instrumentation) => InstrumentedEngineObjectData::wrap(data, instrumentation),
                None => data,
            })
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

    fn complete_selection_set<'a>(
        &'a self,
        selection_set: &'a Arc<RequiredSelectionSet>,
        arguments: &'a JsonMap,
        options: CompleteSelectionSetOptions,
    ) -> BoxFuture<'a, Result<ExecutionResult, Throwable>> {
        async move {
            let parameters = self.require_execution()?;
            self.request.engine.complete_selection_set(parameters, selection_set, None, arguments, options).await
        }
        .boxed()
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

    fn has_modern_node_resolver(&self, type_name: &str) -> bool {
        self.request.dispatcher_registry.node_resolver(type_name).is_some()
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
