//! What tenant code can reach while a request executes.
use std::any::Any;
use std::collections::HashMap;
use std::sync::{Arc, Mutex, MutexGuard, OnceLock, PoisonError};

use futures_util::future::{BoxFuture, FutureExt};
use viaduct_errors::throwable::{IllegalStateException, Throwable};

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
use crate::api::options::{
    CompleteSelectionSetOptions, ResolveRootFieldReferenceOptions, ResolveSelectionSetOptions,
};
use crate::api::required_selection_set::RequiredSelectionSet;
use crate::api::resolver_metadata::ResolverType;
use crate::api::result_path::ResultPath;
use crate::api::viaduct_resolver_instrumentation::{ResolverInstrumentationContext, ViaductResolverInstrumentation};
use crate::api::JsonMap;
use crate::runtime::execution::object_engine_result::ObjectEngineResult;
use crate::runtime::execution::parameters::ExecutionParameters;
use crate::runtime::instrumentation::engine_object_data::InstrumentedEngineObjectData;
use crate::runtime::mat::MatSettings;
use crate::runtime::object_data::lazy::{NodeEngineObjectDataImpl, ObjectRootFieldReference};
use crate::runtime::resolvers::dispatcher::DispatcherRegistry;
use crate::runtime::resolvers::loaders::{FieldDataLoader, NodeDataLoader};
use crate::runtime::resolvers::resolver_data_fetcher::TenantNameResolver;
use crate::runtime::select::project_owned_selections;

/// What all parts of a request share.
pub struct RequestState {
    pub full_schema: FullSchema,
    pub scoped_schema: EngineSchema,
    /// The schema that the operation is executed against, normally the full one.
    pub active_schema: EngineSchema,
    pub request_context: Option<RequestContext>,
    pub selection_set_factory: Arc<dyn EngineSelectionSetFactory>,
    pub dispatcher_registry: Arc<DispatcherRegistry>,
    pub resolver_instrumentation: Arc<dyn ViaductResolverInstrumentation>,
    pub tenant_name_resolver: Arc<dyn TenantNameResolver>,
    pub field_rss_origin_filtering_kill_switch_enabled: bool,
    /// Lets `@bypassPolicyCheck` in a query turn off access checks. Off unless a migration needs it.
    pub bypass_policy_check_directive_enabled: bool,
    pub missing_field_reporter: Arc<dyn ErrorReporter>,
    pub missing_field_errors_enabled: bool,
    /// Whether the client accepts parts of the result later.
    pub incremental_execution_enabled: bool,
    pub mat: MatSettings,
    pub engine: Arc<dyn RuntimeEngine>,
    pub global_id_codec: Arc<dyn GlobalIDCodec>,
    pub caches: RequestCaches,
}

/// What a request remembers. The default is empty.
#[derive(Default)]
pub struct RequestCaches {
    field_loaders: Mutex<HashMap<(String, usize), Arc<FieldDataLoader>>>,
    node_loaders: Mutex<HashMap<String, Arc<NodeDataLoader>>>,
    /// The objects that contain all other results.
    root_results: Mutex<Vec<ObjectEngineResult>>,
}

impl RequestState {
    /// The same request without what it remembers.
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
            caches: RequestCaches::default(),
        }
    }

    /// A resolver that is run again needs another loader, since the first may be waiting for it.
    pub fn field_data_loader(
        &self,
        resolver: &Arc<dyn FieldResolverExecutor>,
        mat_batch_depth: usize,
    ) -> Arc<FieldDataLoader> {
        let mut loaders = lock(&self.caches.field_loaders);
        let loader = loaders.entry((resolver.resolver_id().to_owned(), mat_batch_depth));
        loader.or_insert_with(|| Arc::new(FieldDataLoader::new(resolver.clone()))).clone()
    }
    pub fn node_data_loader(&self, resolver: &Arc<dyn NodeResolverExecutor>) -> Arc<NodeDataLoader> {
        let mut loaders = lock(&self.caches.node_loaders);
        let loader = loaders.entry(resolver.type_name().to_owned());
        loader.or_insert_with(|| Arc::new(NodeDataLoader::new(resolver.clone()))).clone()
    }

    /// Must be called for every object that fields are fetched into and that is not below another.
    pub fn add_root_result(&self, result: &ObjectEngineResult) {
        lock(&self.caches.root_results).push(result.clone());
    }
    /// Must be called at the end of a request. Results can refer to the request: through a `@parent`
    /// field, or if a resolver returned something that has its context.
    pub fn release(&self) {
        let results = std::mem::take(&mut *lock(&self.caches.root_results));
        results.iter().for_each(ObjectEngineResult::clear);
        lock(&self.caches.field_loaders).clear();
        lock(&self.caches.node_loaders).clear();
    }
}

/// Frees the request at the end, also if it is cancelled.
pub(crate) struct Release(pub Arc<RequestState>);
impl Drop for Release {
    fn drop(&mut self) {
        self.0.release();
    }
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

/// What the runtime needs from its engine, in addition to the public interface. Upstream:
/// `SubqueryInstrumentationEngine` and `SelectionSetCompletionEngine`.
pub trait RuntimeEngine: Send + Sync {
    /// The same engine, as tenant code sees it.
    fn as_engine(&self) -> &Arc<dyn Engine>;

    fn resolve_selection_set<'a>(
        &'a self,
        parameters: &'a Arc<ExecutionParameters>,
        selection_set: &'a Arc<dyn EngineSelectionSet>,
        options: ResolveSelectionSetOptions,
        instrumentation: Option<&'a ResolverInstrumentationContext>,
    ) -> BoxFuture<'a, Result<Arc<dyn SyncEngineObjectData>, Throwable>>;

    fn resolve_root_field_reference<'a>(
        &'a self,
        parameters: &'a Arc<ExecutionParameters>,
        root_field_path: &'a [String],
        arguments: &'a JsonMap,
        selection_set: &'a Arc<dyn EngineSelectionSet>,
        options: ResolveRootFieldReferenceOptions,
    ) -> BoxFuture<'a, Result<Option<Arc<dyn EngineObjectData>>, Throwable>>;

    /// Completes selections on `target`, or on the current object if there is none.
    fn complete_selection_set<'a>(
        &'a self,
        parameters: &'a Arc<ExecutionParameters>,
        selection_set: &'a Arc<RequiredSelectionSet>,
        target: Option<ObjectEngineResult>,
        arguments: &'a JsonMap,
        options: CompleteSelectionSetOptions,
    ) -> BoxFuture<'a, Result<ExecutionResult, Throwable>>;
}

/// Upstream has wrappers that add instrumentation or the inputs of a batch. Here these are optional
/// parts of the same context. Cheap to clone.
#[derive(Clone)]
pub struct EngineExecutionContextImpl {
    pub request: Arc<RequestState>,
    /// `None` before execution starts.
    pub execution: Option<Arc<ExecutionParameters>>,
    /// The resolver that uses this context. References that it creates remember it.
    pub current_resolver: Option<Caller>,
    /// The field that this context is for, if any.
    pub field_path: Option<ResultPath>,
    /// Observes the selections that a resolver makes through this context.
    instrumentation: Option<ResolverInstrumentationContext>,
    batch: Option<Arc<BatchContexts>>,
    field_scope: OnceLock<FieldExecutionScope>,
}

/// The contexts that the inputs of a batch came from.
#[derive(Default)]
pub struct BatchContexts {
    pub fields: HashMap<Arc<FieldSelector>, Arc<dyn EngineExecutionContext>>,
    pub nodes: HashMap<NodeSelector, Arc<dyn EngineExecutionContext>>,
}

impl EngineExecutionContextImpl {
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
    pub fn for_execution(parameters: Arc<ExecutionParameters>) -> Self {
        Self { execution: Some(parameters.clone()), ..Self::new(parameters.request.clone()) }
    }
    /// Fails for a context that is not from this engine.
    pub fn of(context: &Arc<dyn EngineExecutionContext>) -> Result<&Self, Throwable> {
        let context: &dyn Any = &**context;
        context.downcast_ref().ok_or_else(|| {
            IllegalStateException("The EngineExecutionContext does not belong to this engine".into()).into()
        })
    }

    #[must_use]
    pub fn with_resolver(mut self, resolver: Caller) -> Self {
        self.current_resolver = Some(resolver);
        self
    }
    #[must_use]
    pub fn with_field_scope(mut self, field_scope: FieldExecutionScope) -> Self {
        self.field_scope = OnceLock::from(field_scope);
        self
    }
    #[must_use]
    pub fn with_attribution(self, attribution: ExecutionAttribution) -> Self {
        let field_scope = FieldExecutionScope { attribution, ..self.field_scope().clone() };
        self.with_field_scope(field_scope)
    }
    #[must_use]
    pub fn with_instrumentation(mut self, instrumentation: ResolverInstrumentationContext) -> Self {
        self.instrumentation = Some(instrumentation);
        self
    }
    /// The inputs can be from different fields, so nothing here may be specific to one of them.
    #[must_use]
    pub fn for_batch(&self, contexts: BatchContexts) -> Self {
        let batch = Self { execution: self.execution.clone(), ..Self::new(self.request.clone()) };
        Self { batch: Some(Arc::new(contexts)), ..batch.with_field_scope(FieldExecutionScope::default()) }
    }

    pub fn field_data_loader(&self, resolver: &Arc<dyn FieldResolverExecutor>) -> Arc<FieldDataLoader> {
        let depth = self.execution.as_ref().map_or(0, |parameters| parameters.mat_batch_depth);
        self.request.field_data_loader(resolver, depth)
    }

    pub fn require_execution(&self) -> Result<&Arc<ExecutionParameters>, Throwable> {
        self.execution.as_ref().ok_or_else(|| SubqueryExecutionException::invalid_execution_handle().into())
    }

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

/// Counts the operations within operations.
async fn counted<T>(operation: BoxFuture<'_, Result<T, Throwable>>) -> Result<T, Throwable> {
    let result = operation.await;
    metrics::counter!("viaduct.subquery.execution", "success" => result.is_ok().to_string()).increment(1);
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
        context.cloned().ok_or_else(|| {
            IllegalStateException("No invocation context was captured for the selector".into()).into()
        })
    }
}
