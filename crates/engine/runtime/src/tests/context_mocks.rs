// Draft only. Source core/engine/runtime/src/testFixtures/kotlin/viaduct/engine/runtime/mocks/ContextMocks.kt
use std::collections::{HashMap, HashSet};
use vd_shared_apiannotations::internal_api::InternalApi;
use vd_engine_api::caller::Caller;
use vd_engine_api::engine::Engine;
use vd_engine_api::engine_execution_context::EngineExecutionContext;
use vd_engine_api::engine_object_data::EngineObjectData;
use vd_engine_api::engine_schema::EngineSchema;
use vd_engine_api::engine_selection_set::EngineSelectionSet;
use vd_engine_api::execution_input::ExecutionInput;
use vd_engine_api::engine_schema::FullSchema;
use vd_engine_api::resolve_root_field_reference_options::ResolveRootFieldReferenceOptions;
use vd_engine_api::resolve_selection_set_options::ResolveSelectionSetOptions;
use vd_engine_api::materialized_field_value_reader::MaterializedFieldValueReader;
use crate::dispatcher_registry::DispatcherRegistry;
use crate::engine_execution_context_impl::EngineExecutionContextFactory;
use crate::engine_execution_context_impl::EngineExecutionContextImpl;
use crate::composite_local_context::CompositeLocalContext;
use vd_service_api::global_id_codec::GlobalIDCodec;
use vd_service_api::global_id_codec_default::GlobalIDCodecDefault;

// Kotlin line 34
pub struct ContextMocks {
    pub my_full_schema: Option<EngineSchema>,
    pub my_dispatcher_registry: Option<DispatcherRegistry>,
    pub my_resolver_instrumentation: Option<Instrumentation>,
// REVIEW excluded engine selector:     pub my_flag_manager: Option<FlagManager>,
    pub my_engine: Option<Engine>,
    pub my_global_id_codec: Option<GlobalIDCodec>,
    pub my_engine_execution_context_factory: Option<EngineExecutionContextFactory>,
    my_engine_execution_context: Option<EngineExecutionContext>,
    pub my_base_local_context: Option<CompositeLocalContext>,
    pub my_scoped_schema: Option<EngineSchema>,
    my_request_context: Option<KotlinAny>,
    incremental_execution: bool,
    pub full_schema: FullSchema,
    pub scoped_schema: EngineSchema,
    pub viaduct_schema: FullSchema,
    pub dispatcher_registry: DispatcherRegistry,
    pub resolver_instrumentation: Instrumentation,
// REVIEW excluded engine selector:     pub flag_manager: FlagManager,
    pub engine: Engine,
    pub global_id_codec: GlobalIDCodec,
    pub engine_execution_context: EngineExecutionContext,
    pub engine_execution_context_impl: EngineExecutionContextImpl,
    pub engine_execution_context_factory: Inferred,
    pub local_context: CompositeLocalContext,
}

impl ContextMocks {
// REVIEW excluded engine selector:     pub fn new(my_full_schema: Option<EngineSchema>, my_dispatcher_registry: Option<DispatcherRegistry>, my_resolver_instrumentation: Option<Instrumentation>, my_flag_manager: Option<FlagManager>, my_engine: Option<Engine>, my_global_id_codec: Option<GlobalIDCodec>, my_engine_execution_context_factory: Option<EngineExecutionContextFactory>, my_engine_execution_context: Option<EngineExecutionContext>, my_base_local_context: Option<CompositeLocalContext>, my_scoped_schema: Option<EngineSchema>, my_request_context: Option<KotlinAny>, incremental_execution: bool) -> Self {
// REVIEW excluded engine selector:         Self { my_full_schema, my_dispatcher_registry, my_resolver_instrumentation, my_flag_manager, my_engine, my_global_id_codec, my_engine_execution_context_factory, my_engine_execution_context, my_base_local_context, my_scoped_schema, my_request_context, incremental_execution, full_schema: todo!("translate SafeQualifiedExpression at Kotlin line 49").unwrap_or_else(|| FullSchema::new(GraphQLSchema::new_schema()::query(GraphQLObjectType::new_object()::name("Query".to_owned())::field(GraphQLFieldDefinition::new_field_definition()::name("empty".to_owned())::type_(Scalars::graph_ql_int))::build())::build())), scoped_schema: my_scoped_schema.unwrap_or_else(|| self.full_schema), viaduct_schema: self.full_schema, dispatcher_registry: my_dispatcher_registry.unwrap_or_else(|| DispatcherRegistry::empty), resolver_instrumentation: my_resolver_instrumentation.unwrap_or_else(|| SimplePerformantInstrumentation::new()), flag_manager: my_flag_manager.unwrap_or_else(|| MockFlagManager::enabled), engine: my_engine.unwrap_or_else(|| NoOpEngine::new()), global_id_codec: my_global_id_codec.unwrap_or_else(|| GlobalIDCodecDefault), engine_execution_context: todo!("derive property at Kotlin line 67"), engine_execution_context_impl: todo!("derive property at Kotlin line 73"), engine_execution_context_factory: my_engine_execution_context_factory.unwrap_or_else(|| EngineExecutionContextFactory::new(self.viaduct_schema, self.dispatcher_registry, self.resolver_instrumentation, self.flag_manager, self.engine, self.global_id_codec, None, MaterializedFieldValueReader::default)), local_context: todo!("derive property at Kotlin line 100") }
    }

    pub fn invocation_context(&self, field_scope: FieldExecutionScope, current_resolver: Option<Caller>, execution_handle: ExecutionHandle) -> EngineExecutionContext { self.engine_execution_context_impl.copy(todo!("translate LambdaExpression at Kotlin line 83"), current_resolver, execution_handle) }
}

// Kotlin line 105
pub struct NoOpEngine {
    pub supports_incremental_execution: bool,
    pub schema: EngineSchema,
}

impl NoOpEngine {
    pub fn new() -> Self {
        Self { supports_incremental_execution: true, schema: todo!("derive property at Kotlin line 108") }
    }

    pub async fn execute(&self, execution_input: ExecutionInput, incremental_execution: bool) -> ExecutionResult { error("NoOpEngine: execute not configured".to_owned()) }

    pub async fn resolve_selection_set(&self, execution_handle: ExecutionHandle, selection_set: EngineSelectionSet, options: ResolveSelectionSetOptions) -> Sync { error("NoOpEngine: resolveSelectionSet not configured".to_owned()) }

    pub async fn resolve_root_field_reference(&self, execution_handle: ExecutionHandle, root_field_path: Vec<String>, arguments: HashMap<String, Option<KotlinAny>>, selection_set: EngineSelectionSet, options: ResolveRootFieldReferenceOptions) -> Option<EngineObjectData> { error("NoOpEngine: resolveRootFieldReference not configured".to_owned()) }
}
