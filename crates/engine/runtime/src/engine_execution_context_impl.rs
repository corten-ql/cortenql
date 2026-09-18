// Draft only. Source core/engine/runtime/src/main/kotlin/viaduct/engine/runtime/EngineExecutionContextImpl.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::batch_execution_context::BatchExecutionContext;
use vd_engine_api::caller::Caller;
use vd_engine_api::complete_selection_set_options::CompleteSelectionSetOptions;
use vd_engine_api::coordinate::Coordinate;
use vd_engine_api::engine::Engine;
use vd_engine_api::engine_execution_context::EngineExecutionContext;
use vd_engine_api::engine_object_data::EngineObjectData;
use vd_engine_api::engine_schema::EngineSchema;
use vd_engine_api::engine_selection_set::EngineSelectionSet;
use vd_engine_api::execution_attribution::ExecutionAttribution;
use vd_engine_api::engine_schema::FullSchema;
use vd_engine_api::required_selection_set::RequiredSelectionSet;
use vd_engine_api::resolution_policy::ResolutionPolicy;
use vd_engine_api::resolve_root_field_reference_options::ResolveRootFieldReferenceOptions;
use vd_engine_api::resolve_selection_set_options::ResolveSelectionSetOptions;
use vd_engine_api::resolver_metadata::ResolverType;
use vd_engine_api::root_field_reference::RootFieldReference;
use vd_engine_api::subquery_execution_exception::SubqueryExecutionException;
use vd_engine_api::resolver_instrumentation_context::ResolverInstrumentationContext;
use vd_engine_api::field_resolver_executor::FieldResolverExecutor;
use vd_engine_api::field_selectivity_provider::FieldSelectivityProvider;
use vd_engine_api::materialized_field_value_reader::MaterializedFieldValueReader;
use vd_engine_api::node_resolver_executor::NodeResolverExecutor;
use crate::object_engine_result::ObjectEngineResult;
use crate::engine_selection_set_factory_impl::EngineSelectionSetFactoryImpl;
use vd_service_api::error_reporter::ErrorReporter;
use vd_service_api::global_id_codec::GlobalIDCodec;

// Kotlin line 42
pub trait SelectionSetCompletionEngine {
    async fn complete_selection_set(&self, execution_handle: ExecutionHandle, selection_set: RequiredSelectionSet, target_result: Option<ObjectEngineResult>, arguments: HashMap<String, Option<KotlinAny>>, options: CompleteSelectionSetOptions) -> ExecutionResult;
}

// Kotlin line 52
pub struct EngineExecutionContextFactory {
    full_schema: FullSchema,
    dispatcher_registry: DispatcherRegistry,
    resolver_instrumentation: Instrumentation,
// REVIEW excluded engine selector:     flag_manager: FlagManager,
    engine: Engine,
    global_id_codec: GlobalIDCodec,
    meter_registry: Option<MeterRegistry>,
    pub field_selectivity_provider: FieldSelectivityProvider,
    resolver_error_reporter: ErrorReporter,
    materialized_field_value_reader: MaterializedFieldValueReader,
    engine_selection_set_factory: Factory,
    field_selectivity: IsResolverSelective,
    owned_selection_projector: Inferred,
}

impl EngineExecutionContextFactory {
// REVIEW excluded engine selector:     pub fn new(full_schema: FullSchema, dispatcher_registry: DispatcherRegistry, resolver_instrumentation: Instrumentation, flag_manager: FlagManager, engine: Engine, global_id_codec: GlobalIDCodec, meter_registry: Option<MeterRegistry>, field_selectivity_provider: FieldSelectivityProvider, resolver_error_reporter: ErrorReporter, materialized_field_value_reader: MaterializedFieldValueReader) -> Self {
// REVIEW excluded engine selector:         Self { full_schema, dispatcher_registry, resolver_instrumentation, flag_manager, engine, global_id_codec, meter_registry, field_selectivity_provider, resolver_error_reporter, materialized_field_value_reader, engine_selection_set_factory: EngineSelectionSetFactoryImpl::new(full_schema), field_selectivity: todo!("translate BinaryExpression at Kotlin line 71"), owned_selection_projector: ResolverSelectionProjector::new(full_schema, dispatcher_registry) }
    }

    pub fn create(&self, scoped_schema: EngineSchema, request_context: Option<KotlinAny>, incremental_execution: bool) -> EngineExecutionContext {
        let is_field_mat_eligible: Box<dyn Fn(Coordinate) -> bool> = todo!("translate LambdaExpression at Kotlin line 80");
// REVIEW excluded engine selector:         return EngineExecutionContextImpl::new(self.full_schema, scoped_schema, request_context, self.engine_selection_set_factory, self.dispatcher_registry, self.resolver_instrumentation, ConcurrentHashMap::new(), ConcurrentHashMap::new(), self.flag_manager.is_enabled(FlagManager::flags::killswitch_field_rss_origin_filtering), self.flag_manager.is_enabled(FlagManager::flags::enable_mat_resolution), self.resolver_error_reporter, self.flag_manager.is_enabled(FlagManager::flags::enable_resolver_output_missing_field_errors), self.engine, self.global_id_codec, self.meter_registry, is_field_mat_eligible, self.owned_selection_projector, self.materialized_field_value_reader, incremental_execution && self.engine.supports_incremental_execution);
    }
}

// Kotlin line 108
pub struct EngineExecutionContextImpl {
    pub full_schema: FullSchema,
    pub scoped_schema: EngineSchema,
    pub request_context: Option<KotlinAny>,
    pub engine_selection_set_factory: Factory,
    pub dispatcher_registry: DispatcherRegistry,
    pub resolver_instrumentation: Instrumentation,
    pub field_data_loaders: ConcurrentHashMap<FieldDataLoaderKey, FieldLoader>,
    pub node_data_loaders: ConcurrentHashMap<String, NodeDataLoader>,
    pub field_rss_origin_filtering_kill_switch_enabled: bool,
    pub mat_resolution_enabled: bool,
    pub resolver_output_missing_field_reporter: ErrorReporter,
    pub resolver_output_missing_field_errors_enabled: bool,
    pub engine: Engine,
    pub global_id_codec: GlobalIDCodec,
    meter_registry: Option<MeterRegistry>,
    pub is_field_mat_eligible: Box<dyn Fn(Coordinate) -> bool>,
    owned_selection_projector: ResolverSelectionProjector,
    pub materialized_field_value_reader: MaterializedFieldValueReader,
    pub data_fetching_environment: Option<DataFetchingEnvironment>,
    pub active_schema: EngineSchema,
    pub field_scope_supplier: Supplier<FieldExecutionScope>,
    pub execution_handle: Option<ExecutionHandle>,
    pub mat_batch_depth: i32,
    pub current_resolver: Option<Caller>,
    pub incremental_execution_enabled: bool,
    pub impl_: EngineExecutionContextImpl,
    pub execution_handle: Option<ExecutionHandle>,
    pub execution_handle: Option<ExecutionHandle>,
    pub field_scope: FieldExecutionScope,
}

impl EngineExecutionContextImpl {
    pub fn new(full_schema: FullSchema, scoped_schema: EngineSchema, request_context: Option<KotlinAny>, engine_selection_set_factory: Factory, dispatcher_registry: DispatcherRegistry, resolver_instrumentation: Instrumentation, field_data_loaders: ConcurrentHashMap<FieldDataLoaderKey, FieldLoader>, node_data_loaders: ConcurrentHashMap<String, NodeDataLoader>, field_rss_origin_filtering_kill_switch_enabled: bool, mat_resolution_enabled: bool, resolver_output_missing_field_reporter: ErrorReporter, resolver_output_missing_field_errors_enabled: bool, engine: Engine, global_id_codec: GlobalIDCodec, meter_registry: Option<MeterRegistry>, is_field_mat_eligible: Box<dyn Fn(Coordinate) -> bool>, owned_selection_projector: ResolverSelectionProjector, materialized_field_value_reader: MaterializedFieldValueReader, data_fetching_environment: Option<DataFetchingEnvironment>, active_schema: EngineSchema, field_scope_supplier: Supplier<FieldExecutionScope>, execution_handle: Option<ExecutionHandle>, mat_batch_depth: i32, current_resolver: Option<Caller>, incremental_execution_enabled: bool) -> Self {
        Self { full_schema, scoped_schema, request_context, engine_selection_set_factory, dispatcher_registry, resolver_instrumentation, field_data_loaders, node_data_loaders, field_rss_origin_filtering_kill_switch_enabled, mat_resolution_enabled, resolver_output_missing_field_reporter, resolver_output_missing_field_errors_enabled, engine, global_id_codec, meter_registry, is_field_mat_eligible, owned_selection_projector, materialized_field_value_reader, data_fetching_environment, active_schema, field_scope_supplier, execution_handle, mat_batch_depth, current_resolver, incremental_execution_enabled, impl_: todo!("derive property at Kotlin line 158"), execution_handle: execution_handle, execution_handle: todo!("derive property at Kotlin line 177"), field_scope: todo!("derive property at Kotlin line 185") }
    }

    pub fn for_batch(&self, invocation_contexts: HashMap<KotlinAny, EngineExecutionContext>) -> EngineExecutionContext { BatchEngineExecutionContext::new(copy(todo!("translate LambdaExpression at Kotlin line 163"), None, None), invocation_contexts) }

    fn require_execution_handle(&self) -> ExecutionHandle { self.execution_handle.unwrap_or_else(|| todo!("map exception to Result at Kotlin line 183")) }

    pub fn create_node_reference(&self, id: String, graph_ql_object_type: GraphQLObjectType) -> Inferred { NodeEngineObjectDataImpl::new(id, graph_ql_object_type, self.dispatcher_registry, self.current_resolver) }

    pub fn create_root_field_reference(&self, root_field_path: Vec<String>, type_: GraphQLObjectType, args: HashMap<String, Option<KotlinAny>>) -> RootFieldReference { ObjectRootFieldReference::new(root_field_path, type_, args, self.current_resolver) }

    pub fn has_modern_node_resolver(&self, type_name: String) -> bool {
        return self.dispatcher_registry.get_node_resolver_dispatcher(type_name) != None;
    }

    pub fn project_owned_selections(&self, selection_set: EngineSelectionSet, resolver_type: ResolverType) -> EngineSelectionSet { self.owned_selection_projector.project(selection_set, resolver_type) }

    pub async fn resolve_selection_set(&self, selection_set: EngineSelectionSet, options: ResolveSelectionSetOptions) -> Sync { resolve_selection_set(selection_set, options, None) }

    pub async fn resolve_selection_set(&self, selection_set: EngineSelectionSet, options: ResolveSelectionSetOptions, instrumentation_context: Option<ResolverInstrumentationContext>) -> Sync {
        let handle = require_execution_handle();
        let effective_options = options.copy(self.field_scope.attribution);
        return todo!("translate CallExpression at Kotlin line 249");
    }

    pub async fn resolve_root_field_reference(&self, root_field_path: Vec<String>, arguments: HashMap<String, Option<KotlinAny>>, selection_set: EngineSelectionSet, caller: Option<Caller>) -> Option<EngineObjectData> {
        let handle = require_execution_handle();
        return todo!("translate CallExpression at Kotlin line 281");
    }

    pub async fn complete_selection_set(&self, selection_set: RequiredSelectionSet, arguments: HashMap<String, Option<KotlinAny>>, options: CompleteSelectionSetOptions) -> ExecutionResult {
        return complete_selection_set(selection_set, None, arguments, options);
    }

    pub async fn complete_selection_set(&self, selection_set: RequiredSelectionSet, target_result: Option<ObjectEngineResult>, arguments: HashMap<String, Option<KotlinAny>>, options: CompleteSelectionSetOptions) -> ExecutionResult {
        let handle = require_execution_handle();
        let completion_engine = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 310").unwrap_or_else(|| error(todo!("translate StringTemplateExpression at Kotlin line 311")));
        return completion_engine.complete_selection_set(handle, selection_set, target_result, arguments, options);
    }

    fn execute_with_metrics<T>(&self, block: Box<dyn Fn() -> T>) -> T {
        return todo!("translate TryExpression at Kotlin line 316");
    }

    fn increment_subquery_execution_counter(&self, success: bool) {
        todo!("translate SafeQualifiedExpression at Kotlin line 325");
    }

    pub fn field_data_loader(&self, resolver: FieldResolverExecutor) -> FieldLoader { self.field_data_loaders.todo!("translate CallExpression at Kotlin line 338") }

    pub fn node_data_loader(&self, resolver: NodeResolverExecutor) -> NodeDataLoader { self.node_data_loaders.todo!("translate CallExpression at Kotlin line 348") }

    pub fn has_resolver(&self, type_name: String, field_name: String) -> bool {
        return self.dispatcher_registry.get_field_resolver_dispatcher(type_name, field_name) != None;
    }

    pub fn copy(&self, active_schema: EngineSchema, field_scope_supplier: Supplier<FieldExecutionScope>, data_fetching_environment: Option<DataFetchingEnvironment>, field_rss_origin_filtering_kill_switch_enabled: bool, mat_resolution_enabled: bool, mat_batch_depth: Option<i32>, execution_handle: Option<ExecutionHandle>, current_resolver: Option<Caller>) -> EngineExecutionContextImpl {
        return EngineExecutionContextImpl::new(self.full_schema, self.scoped_schema, self.request_context, active_schema, self.engine_selection_set_factory, self.dispatcher_registry, self.resolver_instrumentation, self.field_data_loaders, self.node_data_loaders, field_rss_origin_filtering_kill_switch_enabled, mat_resolution_enabled, self.resolver_output_missing_field_reporter, self.resolver_output_missing_field_errors_enabled, self.engine, self.global_id_codec, self.meter_registry, self.is_field_mat_eligible, self.owned_selection_projector, self.materialized_field_value_reader, data_fetching_environment, field_scope_supplier, execution_handle, mat_batch_depth.unwrap_or_else(|| self.mat_batch_depth), current_resolver, self.incremental_execution_enabled);
    }

    pub fn fork_for_shadow_execution(&self) -> EngineExecutionContextImpl { EngineExecutionContextImpl::new(self.full_schema, self.scoped_schema, self.request_context, self.active_schema, self.engine_selection_set_factory, self.dispatcher_registry, self.resolver_instrumentation, ConcurrentHashMap::new(), ConcurrentHashMap::new(), self.field_rss_origin_filtering_kill_switch_enabled, self.mat_resolution_enabled, self.resolver_output_missing_field_reporter, self.resolver_output_missing_field_errors_enabled, self.engine, self.global_id_codec, self.meter_registry, self.is_field_mat_eligible, self.owned_selection_projector, self.materialized_field_value_reader, 0, self.incremental_execution_enabled) }
}

pub struct EngineExecutionContextImpl_Companion {
    pub subquery_execution_meter_name: String,
}

impl EngineExecutionContextImpl_Companion {
    pub fn new() -> Self {
        Self { subquery_execution_meter_name: "viaduct.subquery.execution".to_owned() }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct EngineExecutionContextImpl_FieldExecutionScopeImpl {
    pub fragments: HashMap<String, FragmentDefinition>,
    pub variables: HashMap<String, Option<KotlinAny>>,
    pub resolution_policy: ResolutionPolicy,
    pub attribution: ExecutionAttribution,
    pub caller: Option<Caller>,
}

impl EngineExecutionContextImpl_FieldExecutionScopeImpl {
    pub fn new(fragments: HashMap<String, FragmentDefinition>, variables: HashMap<String, Option<KotlinAny>>, resolution_policy: ResolutionPolicy, attribution: ExecutionAttribution, caller: Option<Caller>) -> Self {
        Self { fragments, variables, resolution_policy, attribution, caller }
    }
}

// Kotlin line 435
#[derive(Debug, Clone, PartialEq)]
pub struct FieldDataLoaderKey {
    pub resolver_id: String,
    pub mat_batch_depth: i32,
}

impl FieldDataLoaderKey {
    pub fn new(resolver_id: String, mat_batch_depth: i32) -> Self {
        Self { resolver_id, mat_batch_depth }
    }
}

// Kotlin line 445
pub struct BatchEngineExecutionContext {
    pub impl_: EngineExecutionContextImpl,
    invocation_contexts: HashMap<KotlinAny, EngineExecutionContext>,
}

impl BatchEngineExecutionContext {
    pub fn new(impl_: EngineExecutionContextImpl, invocation_contexts: HashMap<KotlinAny, EngineExecutionContext>) -> Self {
        Self { impl_, invocation_contexts }
    }

    pub fn field_data_loader(&self, resolver: FieldResolverExecutor) -> FieldLoader { self.impl_.field_data_loader(resolver) }

    pub fn node_data_loader(&self, resolver: NodeResolverExecutor) -> NodeDataLoader { self.impl_.node_data_loader(resolver) }

    pub fn invocation_context_for(&self, selector: KotlinAny) -> EngineExecutionContext { todo!("translate CallExpression at Kotlin line 456") }
}
