// Draft only. Source core/engine/api/src/testFixtures/kotlin/viaduct/engine/api/mocks/Mocks.kt
use std::collections::{HashMap, HashSet};
use vd_shared_apiannotations::experimental_api::ExperimentalApi;
use vd_shared_apiannotations::visible_for_test::VisibleForTest;
use vd_shared_dataloader::mock_next_tick_dispatcher::MockNextTickDispatcher;
use vd_engine_wiring::viaduct_schema_load_exception::ViaductSchemaLoadException;
use vd_engine_wiring::viaduct_wiring_factory::ViaductWiringFactory;
use crate::checker_metadata::CheckerMetadata;
use crate::checker_result::CheckerResult;
use crate::checker_result_context::CheckerResultContext;
use crate::coordinate::Coordinate;
use crate::engine_execution_context::EngineExecutionContext;
use crate::engine_object_data::EngineObjectData;
use crate::engine_schema::EngineSchema;
use crate::engine_selection_set::EngineSelectionSet;
use crate::execution_attribution::ExecutionAttribution;
use crate::required_selection_set::RequiredSelectionSet;
use crate::resolved_engine_object_data::ResolvedEngineObjectData;
use crate::resolver_metadata::ResolverMetadata;
use crate::variables_resolver::VariablesResolver;
use crate::resolver_instrumentation_context::ResolverInstrumentationContext;
use crate::selections_parser::SelectionsParser;
use crate::checker_executor::CheckerExecutor;
use crate::checker_executor_factory::CheckerExecutorFactory;
use crate::coroutine_interop::CoroutineInterop;
use crate::field_resolver_executor::FieldResolverExecutor;
use crate::node_resolver_executor::NodeResolverExecutor;
use crate::proxy_resolver_factory::ProxyResolverFactory;
use crate::variable_definitions::VariableFromArgumentDefinitions;
use crate::variable_definitions::VariableFromFieldDefinitions;
use crate::variable_definitions::VariableFromFunctionDefinitions;
use vd_engine_runtime::dispatcher_registry::DispatcherRegistry;
use crate::query_plan_execution_condition::QueryPlanExecutionCondition;
use vd_engine_runtime::default_coroutine_interop::DefaultCoroutineInterop;
use vd_engine_runtime::tests::context_mocks::ContextMocks;
use vd_engine_runtime::tests::mocks::create_dispatcher_registry;
use vd_engine_runtime::engine_selection_set_factory_impl::EngineSelectionSetFactoryImpl;
use vd_engine_runtime::engine_selection_set_impl::EngineSelectionSetImpl;
use vd_engine_runtime::executor_validator::ExecutorValidatorContext;
use vd_engine_runtime::dispatcher_registry_factory::StandardDispatcherRegistryFactory;
use vd_engine_runtime::validator::Validator;
use vd_shared_graphql::default_schema_factory::DefaultSchemaFactory;
use vd_shared_graphql::parsed_selections::ParsedSelections;
use vd_service_api::code_injector::CodeInjector;
use vd_service_api::tenant_module_injector_factory::TenantModuleInjectorFactory;

// Kotlin line 72
pub type CheckerFn = Box<dyn Fn(HashMap<String, Option<KotlinAny>>, HashMap<String, Sync>) -> ()>;

// Kotlin line 73
pub type NodeBatchResolverFn = Box<dyn Fn(Vec<Selector>, EngineExecutionContext) -> HashMap<Selector, Result<EngineObjectData>>>;

// Kotlin line 74
pub type NodeUnbatchedResolverFn = Box<dyn Fn(String, Option<EngineSelectionSet>, EngineExecutionContext) -> EngineObjectData>;

// Kotlin line 75
pub type FieldUnbatchedResolverFn = Box<dyn Fn(HashMap<String, Option<KotlinAny>>, Sync, Sync, Option<EngineSelectionSet>, EngineExecutionContext) -> Option<KotlinAny>>;

// Kotlin line 83
pub type FieldBatchResolverFn = Box<dyn Fn(Vec<Selector>, EngineExecutionContext) -> HashMap<Selector, Result<Option<KotlinAny>>>>;

// Kotlin line 84
pub type VariablesResolverFn = Box<dyn Fn(ResolveCtx, EngineExecutionContext) -> HashMap<String, Option<KotlinAny>>>;

// Kotlin line 86
pub fn create_coroutine_interop() -> CoroutineInterop { DefaultCoroutineInterop }

// Kotlin line 88
pub fn create_execution_strategy() -> ExecutionStrategy { AsyncExecutionStrategy::new(SimpleDataFetcherExceptionHandler::new()) }

// Kotlin line 90
pub fn create_instrumentation() -> Instrumentation { ChainedInstrumentation::new(vec![]) }

// Kotlin line 92
pub fn variables(receiver: EngineSelectionSet) -> Inferred { self.variables }

// Kotlin line 94
pub fn create_engine_selection_set(parsed_selections: ParsedSelections, viaduct_schema: EngineSchema, variables: HashMap<String, Option<KotlinAny>>) -> EngineSelectionSet { EngineSelectionSetImpl::create(parsed_selections, variables, viaduct_schema) }

// Kotlin line 105
pub fn create_engine_selection_set_factory(viaduct_schema: EngineSchema) -> Inferred { EngineSelectionSetFactoryImpl::new(viaduct_schema) }

// Kotlin line 107
pub fn create_rss(type_name: String, selection_string: String, variable_providers: Vec<VariablesResolver>, for_checker: bool, attribution: ExecutionAttribution, execution_condition: QueryPlanExecutionCondition) -> Inferred { RequiredSelectionSet::new(SelectionsParser::parse(type_name, selection_string), variable_providers, for_checker, attribution, execution_condition) }

// Kotlin line 116
pub struct MockVariablesResolver {
    pub names: String,
    pub required_selection_set: Option<RequiredSelectionSet>,
    pub resolve_fn: VariablesResolverFn,
    pub variable_names: HashSet<String>,
}

impl MockVariablesResolver {
    pub fn new(names: String, required_selection_set: Option<RequiredSelectionSet>, resolve_fn: VariablesResolverFn) -> Self {
        Self { names, required_selection_set, resolve_fn, variable_names: names.to_set() }
    }

    pub async fn resolve(&self, ctx: ResolveCtx, context: EngineExecutionContext) -> HashMap<String, Option<KotlinAny>> { resolve_fn(ctx, context) }
}

// Kotlin line 129
pub fn create_schema(sdl: String) -> EngineSchema {
    let tdr = SchemaParser::new()::parse(sdl)::todo!("translate CallExpression at Kotlin line 137");
    return EngineSchema::new(SchemaGenerator::new()::make_executable_schema(tdr, RuntimeWiring::mocked_wiring));
}

// Kotlin line 143
pub fn create_schema_with_wiring(sdl: String, allow_existing_default_schema_components: bool, airbnb_mode_enabled: bool) -> EngineSchema {
    let tdr = SchemaParser::new()::parse(sdl);
    todo!("translate TryExpression at Kotlin line 158");
    let actual_wiring_factory = ViaductWiringFactory::new(DefaultCoroutineInterop);
    let wiring = RuntimeWiring::new_runtime_wiring()::wiring_factory(actual_wiring_factory)::todo!("translate CallExpression at Kotlin line 171")::build();
    return EngineSchema::new(SchemaGenerator::new()::make_executable_schema(tdr, wiring));
}

// Kotlin line 179
pub struct MockSchema {
    pub minimal: EngineSchema,
}

impl MockSchema {
    pub fn new() -> Self {
        Self { minimal: create_schema("extend type Query { empty: Int }".to_owned()) }
    }

    pub fn mk(&self, sdl: String) -> Inferred { create_schema(sdl) }
}

// Kotlin line 185
pub struct MockFieldUnbatchedResolverExecutor {
    pub object_selection_set: Option<RequiredSelectionSet>,
    pub query_selection_set: Option<RequiredSelectionSet>,
    pub is_selective: bool,
    pub resolver_name: String,
    pub argument_variables: VariableFromArgumentDefinitions,
    pub resolver_id: String,
    pub object_field_variables: VariableFromFieldDefinitions,
    pub query_field_variables: VariableFromFieldDefinitions,
    pub variables_from_function_provider: Option<VariableFromFunctionDefinitions>,
    pub unbatched_resolve_fn: FieldUnbatchedResolverFn,
    pub is_batching: bool,
    pub metadata: Inferred,
}

impl MockFieldUnbatchedResolverExecutor {
    pub fn new(object_selection_set: Option<RequiredSelectionSet>, query_selection_set: Option<RequiredSelectionSet>, is_selective: bool, resolver_name: String, argument_variables: VariableFromArgumentDefinitions, resolver_id: String, object_field_variables: VariableFromFieldDefinitions, query_field_variables: VariableFromFieldDefinitions, variables_from_function_provider: Option<VariableFromFunctionDefinitions>, unbatched_resolve_fn: FieldUnbatchedResolverFn) -> Self {
        Self { object_selection_set, query_selection_set, is_selective, resolver_name, argument_variables, resolver_id, object_field_variables, query_field_variables, variables_from_function_provider, unbatched_resolve_fn, is_batching: false, metadata: ResolverMetadata::for_mock(resolver_name) }
    }

    pub async fn batch_resolve(&self, selectors: Vec<Selector>, context: EngineExecutionContext, instrumentation_context: Option<ResolverInstrumentationContext>) -> HashMap<Selector, Result<Option<KotlinAny>>> {
        todo!("translate CallExpression at Kotlin line 206");
        let selector = selectors.first();
        return map_of(todo!("translate BinaryExpression at Kotlin line 208"));
    }
}

pub struct MockFieldUnbatchedResolverExecutor_Companion {
    pub null: MockFieldUnbatchedResolverExecutor,
}

impl MockFieldUnbatchedResolverExecutor_Companion {
    pub fn new() -> Self {
        Self { null: todo!("translate CallExpression at Kotlin line 213") }
    }
}

// Kotlin line 217
pub struct MockFieldBatchResolverExecutor {
    pub object_selection_set: Option<RequiredSelectionSet>,
    pub query_selection_set: Option<RequiredSelectionSet>,
    pub is_selective: bool,
    pub resolver_name: String,
    pub argument_variables: VariableFromArgumentDefinitions,
    pub resolver_id: String,
    pub object_field_variables: VariableFromFieldDefinitions,
    pub query_field_variables: VariableFromFieldDefinitions,
    pub variables_from_function_provider: Option<VariableFromFunctionDefinitions>,
    pub batch_resolve_fn: FieldBatchResolverFn,
    pub is_batching: bool,
    pub metadata: Inferred,
}

impl MockFieldBatchResolverExecutor {
    pub fn new(object_selection_set: Option<RequiredSelectionSet>, query_selection_set: Option<RequiredSelectionSet>, is_selective: bool, resolver_name: String, argument_variables: VariableFromArgumentDefinitions, resolver_id: String, object_field_variables: VariableFromFieldDefinitions, query_field_variables: VariableFromFieldDefinitions, variables_from_function_provider: Option<VariableFromFunctionDefinitions>, batch_resolve_fn: FieldBatchResolverFn) -> Self {
        Self { object_selection_set, query_selection_set, is_selective, resolver_name, argument_variables, resolver_id, object_field_variables, query_field_variables, variables_from_function_provider, batch_resolve_fn, is_batching: true, metadata: ResolverMetadata::for_mock(resolver_name) }
    }

    pub async fn batch_resolve(&self, selectors: Vec<Selector>, context: EngineExecutionContext, instrumentation_context: Option<ResolverInstrumentationContext>) -> HashMap<Selector, Result<Option<KotlinAny>>> { batch_resolve_fn(selectors, context) }
}

// Kotlin line 240
pub fn test_scheduler() -> TestCoroutineScheduler { TestCoroutineScheduler::new() }

// Kotlin line 242
pub fn internal_dispatcher() -> TestDispatcher { UnconfinedTestDispatcher::new(test_scheduler) }

// Kotlin line 245
pub fn invoke(receiver: FieldResolverExecutor, full_schema: EngineSchema, coord: Coordinate, arguments: HashMap<String, Option<KotlinAny>>, object_value: HashMap<String, Option<KotlinAny>>, query_value: HashMap<String, Option<KotlinAny>>, selections: Option<EngineSelectionSet>, context: EngineExecutionContext) -> Inferred { todo!("translate CallExpression at Kotlin line 254") }

// Kotlin line 266
pub fn invoke(receiver: CheckerExecutor, full_schema: EngineSchema, coord: Coordinate, arguments: HashMap<String, Option<KotlinAny>>, object_data_map: HashMap<String, HashMap<String, Option<KotlinAny>>>, context: EngineExecutionContext, checker_type: CheckerType) -> Inferred { todo!("translate CallExpression at Kotlin line 274") }

// Kotlin line 280
pub struct MockCheckerErrorResult {
    pub error: KotlinError,
}

impl MockCheckerErrorResult {
    pub fn new(error: KotlinError) -> Self {
        Self { error }
    }

    pub fn is_error_for_resolver(&self, ctx: CheckerResultContext) -> bool {
        return true;
    }

    pub fn combine(&self, field_result: Error) -> Error {
        return field_result;
    }
}

// Kotlin line 290
pub struct MockCheckerExecutor {
    pub required_selection_sets: HashMap<String, Option<RequiredSelectionSet>>,
    pub checker_metadata: Option<CheckerMetadata>,
    pub execute_fn: CheckerFn,
}

impl MockCheckerExecutor {
    pub fn new(required_selection_sets: HashMap<String, Option<RequiredSelectionSet>>, checker_metadata: Option<CheckerMetadata>, execute_fn: CheckerFn) -> Self {
        Self { required_selection_sets, checker_metadata, execute_fn }
    }

    pub async fn execute(&self, arguments: HashMap<String, Option<KotlinAny>>, object_data_map: HashMap<String, Sync>, context: EngineExecutionContext, checker_type: CheckerType) -> CheckerResult {
        todo!("translate TryExpression at Kotlin line 301");
        return CheckerResult::success;
    }
}

// Kotlin line 312
pub struct MockNodeUnbatchedResolverExecutor {
    pub type_name: String,
    pub is_selective: bool,
    pub unbatched_resolve_fn: NodeUnbatchedResolverFn,
    pub metadata: ResolverMetadata,
    pub is_batching: bool,
}

impl MockNodeUnbatchedResolverExecutor {
    pub fn new(type_name: String, is_selective: bool, unbatched_resolve_fn: NodeUnbatchedResolverFn) -> Self {
        Self { type_name, is_selective, unbatched_resolve_fn, metadata: ResolverMetadata::for_mock(format!("Node:{}", type_name)), is_batching: false }
    }

    pub async fn resolve(&self, selectors: Vec<Selector>, context: EngineExecutionContext, instrumentation_context: Option<ResolverInstrumentationContext>) -> HashMap<Selector, Result<EngineObjectData>> {
        return selectors.todo!("translate CallExpression at Kotlin line 326");
    }
}

// Kotlin line 336
pub struct MockNodeBatchResolverExecutor {
    pub type_name: String,
    pub is_selective: bool,
    pub batch_resolve_fn: NodeBatchResolverFn,
    pub metadata: ResolverMetadata,
    pub is_batching: bool,
}

impl MockNodeBatchResolverExecutor {
    pub fn new(type_name: String, is_selective: bool, batch_resolve_fn: NodeBatchResolverFn) -> Self {
        Self { type_name, is_selective, batch_resolve_fn, metadata: ResolverMetadata::for_mock(format!("Node:{}", type_name)), is_batching: true }
    }

    pub async fn resolve(&self, selectors: Vec<Selector>, context: EngineExecutionContext, instrumentation_context: Option<ResolverInstrumentationContext>) -> HashMap<Selector, Result<EngineObjectData>> { batch_resolve_fn(selectors, context) }
}

// Kotlin line 352
// REVIEW excluded engine selector: pub fn to_dispatcher_registry_factory(receiver: Vec<MockTenantModuleBootstrapper>, validator: Validator<ExecutorValidatorContext>, checker_executor_factory: CheckerExecutorFactory, proxy_resolver_factory: ProxyResolverFactory, flag_manager: FlagManager) -> StandardDispatcherRegistryFactory {
    let registries_by_tenant = todo!("translate CallExpression at Kotlin line 360").to_map();
// REVIEW excluded engine selector:     return StandardDispatcherRegistryFactory::new(registries_by_tenant.todo!("translate CallExpression at Kotlin line 368"), todo!("translate ObjectLiteralExpression at Kotlin line 371"), validator, checker_executor_factory, proxy_resolver_factory, flag_manager);
}

// Kotlin line 384
pub struct MockTenantModuleBootstrapper {
    pub full_schema: EngineSchema,
    pub field_resolver_executors: Vec<(Coordinate, FieldResolverExecutor)>,
    pub node_resolver_executors: Vec<(String, NodeResolverExecutor)>,
    pub checker_executors: HashMap<Coordinate, CheckerExecutor>,
    pub type_checker_executors: HashMap<String, CheckerExecutor>,
    pub context_mocks: Inferred,
}

impl MockTenantModuleBootstrapper {
    pub fn new(full_schema: EngineSchema, field_resolver_executors: Vec<(Coordinate, FieldResolverExecutor)>, node_resolver_executors: Vec<(String, NodeResolverExecutor)>, checker_executors: HashMap<Coordinate, CheckerExecutor>, type_checker_executors: HashMap<String, CheckerExecutor>) -> Self {
        Self { full_schema, field_resolver_executors, node_resolver_executors, checker_executors, type_checker_executors, context_mocks: todo!("derive property at Kotlin line 458") }
    }

    pub fn to_engine_test_module(&self) -> EngineTestModule { EngineTestModule::new(self.full_schema, self.field_resolver_executors, self.node_resolver_executors, self.checker_executors, self.type_checker_executors) }

    pub fn resolver_at(&self, coord: Coordinate) -> Inferred { self.field_resolver_executors.todo!("translate CallExpression at Kotlin line 406").second }

    pub fn checker_at(&self, coord: Coordinate) -> Inferred { self.checker_executors[coord] }

    pub fn resolve_field(&self, coord: Coordinate, arguments: HashMap<String, Option<KotlinAny>>, object_value: HashMap<String, Option<KotlinAny>>, query_value: HashMap<String, Option<KotlinAny>>, selections: Option<EngineSelectionSet>, context: EngineExecutionContext) -> Inferred { resolver_at(coord).invoke(self.full_schema, coord, arguments, object_value, query_value, selections, context) }

    pub fn check_field(&self, coord: Coordinate, arguments: HashMap<String, Option<KotlinAny>>, object_data_map: HashMap<String, HashMap<String, Option<KotlinAny>>>, context: EngineExecutionContext) -> Inferred { todo!("translate PostfixExpression at Kotlin line 445").invoke(self.full_schema, coord, arguments, object_data_map, context) }

    pub fn to_dispatcher_registry(&self, checker_executors: Option<HashMap<Coordinate, CheckerExecutor>>, type_checker_executors: Option<HashMap<String, CheckerExecutor>>) -> DispatcherRegistry { create_dispatcher_registry(self.field_resolver_executors.to_map(), self.node_resolver_executors.to_map(), checker_executors.unwrap_or_else(|| self.checker_executors), type_checker_executors.unwrap_or_else(|| self.type_checker_executors)) }
}

pub struct MockTenantModuleBootstrapper_Companion {

}

impl MockTenantModuleBootstrapper_Companion {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn invoke(&self, schema_sdl: String, block: Inferred) -> Inferred { invoke(create_schema_with_wiring(schema_sdl), block) }

    pub fn invoke(&self, schema_with_wiring: EngineSchema, block: Inferred) -> Inferred { MockTenantModuleDSL::new(schema_with_wiring, Unit)::todo!("translate CallExpression at Kotlin line 428")::create() }
}

// Kotlin line 466
pub fn create_engine_object_data(graph_ql_object_type: GraphQLObjectType, data: HashMap<String, Option<KotlinAny>>) -> ResolvedEngineObjectData {
    todo!("translate NamedFunction at Kotlin line 470");
    return ResolvedEngineObjectData::Builder::new(graph_ql_object_type)::todo!("translate CallExpression at Kotlin line 493")::build();
}

// Kotlin line 501
pub struct MockCheckerExecutorFactory {
    pub checker_executors: Option<HashMap<Coordinate, CheckerExecutor>>,
    pub type_checker_executors: Option<HashMap<String, CheckerExecutor>>,
}

impl MockCheckerExecutorFactory {
    pub fn new(checker_executors: Option<HashMap<Coordinate, CheckerExecutor>>, type_checker_executors: Option<HashMap<String, CheckerExecutor>>) -> Self {
        Self { checker_executors, type_checker_executors }
    }

    pub fn checker_executor_for_field(&self, schema: EngineSchema, type_name: String, field_name: String) -> Option<CheckerExecutor> {
        return todo!("translate SafeQualifiedExpression at Kotlin line 510");
    }

    pub fn checker_executor_for_type(&self, schema: EngineSchema, type_name: String) -> Option<CheckerExecutor> {
        return todo!("translate SafeQualifiedExpression at Kotlin line 517");
    }
}

// Kotlin line 521
pub struct Samples {
    pub test_schema: Inferred,
    pub mock_tenant_module: Inferred,
}

impl Samples {
    pub fn new() -> Self {
        Self { test_schema: create_schema_with_wiring(todo!("translate StringTemplateExpression at Kotlin line 523").trim_indent()), mock_tenant_module: todo!("translate CallExpression at Kotlin line 540") }
    }
}
