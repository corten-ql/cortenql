// Draft only. Source core/engine/runtime/src/testFixtures/kotlin/viaduct/engine/runtime/execution/ExecutionTestHelpers.kt
use std::collections::{HashMap, HashSet};
use vd_shared_arbitrary::config::Config;
use vd_engine_api::checker_result::CheckerResult;
use vd_engine_api::coordinate::Coordinate;
use vd_engine_api::engine_execution_context::EngineExecutionContext;
use vd_engine_api::engine_object_data::EngineObjectData;
use vd_engine_api::engine_schema::EngineSchema;
use vd_engine_api::engine_selection_set::EngineSelectionSet;
use vd_engine_api::required_selection_set::RequiredSelectionSet;
use vd_engine_api::resolve_selection_set_options::ResolveSelectionSetOptions;
use vd_engine_api::chained_modern_gj_instrumentation::ChainedModernGJInstrumentation;
use vd_engine_api::viaduct_modern_gj_instrumentation::ViaductModernGJInstrumentation;
use vd_engine_api::checker_executor::CheckerExecutor;
use vd_engine_api::coroutine_interop::CoroutineInterop;
use crate::checker_dispatcher::CheckerDispatcher;
use crate::dispatcher_registry::DispatcherRegistry;
use crate::engine_object_data_factory::EngineObjectDataFactory;
use crate::required_selection_set_registry::RequiredSelectionSetRegistry;
use crate::composite_local_context::CompositeLocalContext;
use crate::tests::context_mocks::ContextMocks;

// Kotlin line 60
pub struct ExecutionTestHelpers {
    pub supported_scalars: Inferred,
}

impl ExecutionTestHelpers {
    pub fn new() -> Self {
        Self { supported_scalars: vec![ExtendedScalars::date, ExtendedScalars::time, ExtendedScalars::json, ExtendedScalars::graph_ql_short, ExtendedScalars::graph_ql_byte] }
    }

    pub async fn execute_viaduct_modern_graph_ql(&self, sdl: String, resolvers: HashMap<String, HashMap<String, DataFetcher<KotlinAny>>>, query: String, variables: HashMap<String, Option<KotlinAny>>, type_resolvers: HashMap<String, TypeResolver>, field_checker_dispatchers: HashMap<Coordinate, CheckerDispatcher>, type_checker_dispatchers: HashMap<String, CheckerDispatcher>, instrumentations: Vec<Instrumentation>, query_plan_factory: QueryPlanFactory, dispatcher_registry: Option<DispatcherRegistry>, required_selection_set_registry: RequiredSelectionSetRegistry, airbnb_bypass_policy_check_during_completion: bool) -> ExecutionResult {
        let schema = create_schema(sdl, resolvers, type_resolvers);
        let base_dispatcher_registry = dispatcher_registry.unwrap_or_else(|| DispatcherRegistry::Impl::new(HashMap::new(), HashMap::new(), field_checker_dispatchers, type_checker_dispatchers));
        let effective_dispatcher_registry = if required_selection_set_registry != RequiredSelectionSetRegistry::empty {
            TestDispatcherRegistryWithRSS::new(base_dispatcher_registry, required_selection_set_registry);
        } else {
            base_dispatcher_registry;
        };
        let modern_graph_ql = create_viaduct_graph_ql(schema, instrumentations, query_plan_factory, airbnb_bypass_policy_check_during_completion);
        return execute_query(schema, modern_graph_ql, query, variables, effective_dispatcher_registry);
    }

    pub fn create_schema(&self, sdl: String, resolvers: HashMap<String, HashMap<String, DataFetcher<KotlinAny>>>, type_resolvers: HashMap<String, TypeResolver>) -> EngineSchema { create_schema(sdl, create_runtime_wiring(resolvers, type_resolvers)) }

    pub fn create_schema(&self, sdl: String, runtime_wiring: RuntimeWiring) -> EngineSchema {
        let type_definition_registry = SchemaParser::new()::parse(sdl);
        return EngineSchema::new(SchemaGenerator::new()::make_executable_schema(type_definition_registry, runtime_wiring));
    }

    pub fn create_runtime_wiring(&self, resolvers: HashMap<String, HashMap<String, DataFetcher<KotlinAny>>>, type_resolvers: HashMap<String, TypeResolver>) -> RuntimeWiring {
        return RuntimeWiring::new_runtime_wiring()::todo!("translate CallExpression at Kotlin line 161")::build();
    }

    pub fn create_viaduct_graph_ql(&self, schema: EngineSchema, preparsed_document_provider: PreparsedDocumentProvider, instrumentations: Vec<Instrumentation>, coroutine_interop: CoroutineInterop, query_plan_factory: QueryPlanFactory, airbnb_bypass_policy_check_during_completion: bool) -> GraphQL {
        let exec_param_factory = ExecutionParameters::Factory::new(query_plan_factory);
        let access_check_runner = AccessCheckRunner::new(coroutine_interop);
        let execution_strategy_factory = ViaductExecutionStrategy::factory::Impl::new(ExceptionHandlerWithFuture::new(), exec_param_factory, access_check_runner, coroutine_interop, airbnb_bypass_policy_check_during_completion);
        return GraphQL::new_graph_ql(schema.schema)::preparsed_document_provider(preparsed_document_provider)::query_execution_strategy(execution_strategy_factory.create(false))::mutation_execution_strategy(execution_strategy_factory.create(true))::subscription_execution_strategy(execution_strategy_factory.create(false))::instrumentation(mk_instrumentation(instrumentations))::build();
    }

    fn mk_instrumentation(&self, instrumentations: Vec<Instrumentation>) -> Instrumentation { if instrumentations.is_not_empty() {
        ChainedModernGJInstrumentation::new(instrumentations.todo!("translate CallExpression at Kotlin line 218"));
    } else {
        SimplePerformantInstrumentation::instance;
    } }

    pub fn create_gj_graph_ql(&self, schema: EngineSchema, preparsed_document_provider: PreparsedDocumentProvider, instrumentations: Vec<Instrumentation>) -> GraphQL {
        return GraphQL::new_graph_ql(schema.schema)::preparsed_document_provider(preparsed_document_provider)::instrumentation(ChainedInstrumentation::new(instrumentations))::query_execution_strategy(AsyncExecutionStrategy::new(ExceptionHandlerWithFuture::new()))::mutation_execution_strategy(AsyncSerialExecutionStrategy::new(ExceptionHandlerWithFuture::new()))::subscription_execution_strategy(AsyncSerialExecutionStrategy::new(ExceptionHandlerWithFuture::new()))::build();
    }

    pub async fn execute_query(&self, schema: EngineSchema, graph_ql: GraphQL, query: String, variables: HashMap<String, Option<KotlinAny>>, dispatcher_registry: DispatcherRegistry) -> ExecutionResult {
        let execution_input = create_execution_input(schema, query, variables, dispatcher_registry);
        return graph_ql.execute_async(execution_input).await_();
    }

// REVIEW excluded engine selector:     pub fn create_execution_input(&self, schema: EngineSchema, query: String, variables: HashMap<String, Option<KotlinAny>>, operation_name: Option<String>, context: GraphQLContext, dispatcher_registry: DispatcherRegistry, flag_manager: FlagManager, incremental_execution: bool) -> ExecutionInput { ExecutionInput::new_execution_input()::query(query)::todo!("translate CallExpression at Kotlin line 264")::variables(variables)::local_context(create_local_context(schema, dispatcher_registry, flag_manager, incremental_execution))::todo!("translate CallExpression at Kotlin line 267")::build() }

// REVIEW excluded engine selector:     pub fn create_local_context(&self, schema: EngineSchema, dispatcher_registry: DispatcherRegistry, flag_manager: FlagManager, incremental_execution: bool) -> CompositeLocalContext { ContextMocks::new(schema, flag_manager, dispatcher_registry, incremental_execution)::local_context }

    pub fn run_execution_test<T>(&self, block: Inferred) -> T { todo!("translate CallExpression at Kotlin line 293") }
}

pub struct ExecutionTestHelpers_TestDispatcherRegistryWithRSS {
    delegate: DispatcherRegistry,
    rss_delegate: RequiredSelectionSetRegistry,
}

impl ExecutionTestHelpers_TestDispatcherRegistryWithRSS {
    pub fn new(delegate: DispatcherRegistry, rss_delegate: RequiredSelectionSetRegistry) -> Self {
        Self { delegate, rss_delegate }
    }

    pub fn get_field_resolver_required_selection_sets(&self, type_name: String, field_name: String) -> Vec<RequiredSelectionSet> {
        let delegate_result = self.rss_delegate.get_field_resolver_required_selection_sets(type_name, field_name);
        return delegate_result.todo!("translate CallExpression at Kotlin line 112");
    }

    pub fn get_field_checker_required_selection_sets(&self, type_name: String, field_name: String) -> Vec<RequiredSelectionSet> {
        let delegate_result = self.rss_delegate.get_field_checker_required_selection_sets(type_name, field_name);
        return delegate_result.todo!("translate CallExpression at Kotlin line 121");
    }

    pub fn get_type_checker_required_selection_sets(&self, type_name: String) -> Vec<RequiredSelectionSet> {
        let delegate_result = self.rss_delegate.get_type_checker_required_selection_sets(type_name);
        return delegate_result.todo!("translate CallExpression at Kotlin line 129");
    }
}

pub struct ExecutionTestHelpers_ExceptionHandlerWithFuture {

}

impl ExecutionTestHelpers_ExceptionHandlerWithFuture {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn handle_exception(&self, handler_parameters: Option<DataFetcherExceptionHandlerParameters>) -> CompletableFuture<Option<DataFetcherExceptionHandlerResult>> {
        return todo!("translate CallExpression at Kotlin line 302");
    }
}

// Kotlin line 309
pub struct TypeResolvers {
    pub typename: TypeResolver,
}

impl TypeResolvers {
    pub fn new() -> Self {
        Self { typename: todo!("translate CallExpression at Kotlin line 315") }
    }

    pub fn const_(&self, name: String) -> TypeResolver { todo!("translate CallExpression at Kotlin line 312") }
}

// Kotlin line 322
pub struct DataFetchers {
    pub empty_map: DataFetcher<Option<KotlinAny>>,
}

impl DataFetchers {
    pub fn new() -> Self {
        Self { empty_map: todo!("translate CallExpression at Kotlin line 324") }
    }
}

// Kotlin line 327
pub fn viaduct_execution_input(receiver: Companion, schema: EngineSchema, cfg: Config) -> Arb<ExecutionInput> { Arb::graph_ql_execution_input(schema, cfg)::as_viaduct_execution_input(schema) }

// Kotlin line 333
pub fn as_viaduct_execution_input(receiver: Arb<ExecutionInput>, schema: EngineSchema) -> Arb<ExecutionInput> { todo!("translate CallExpression at Kotlin line 334") }

// Kotlin line 348
pub fn dump(receiver: ExecutionInput) -> String { todo!("translate StringTemplateExpression at Kotlin line 349").trim_margin() }

// Kotlin line 356
pub struct DocumentCache {
    cache: Inferred,
}

impl DocumentCache {
    pub fn new() -> Self {
        Self { cache: Caffeine::new_builder()::maximum_size(10)::build() }
    }

    pub fn get_document_async(&self, execution_input: ExecutionInput, parse_and_validate_function: Function<ExecutionInput, PreparsedDocumentEntry>) -> Option<CompletableFuture<Option<PreparsedDocumentEntry>>> { CompletableFuture::completed_future(self.cache.todo!("translate CallExpression at Kotlin line 368")) }
}

// Kotlin line 374
pub struct CheckerDispatchers {

}

impl CheckerDispatchers {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn success(&self, required_selection_sets: HashMap<String, Option<RequiredSelectionSet>>) -> CheckerDispatcher {
        let mut dispatcher = todo!("translate ObjectLiteralExpression at Kotlin line 376");
        dispatcher.executor = todo!("translate ObjectLiteralExpression at Kotlin line 388");
        return dispatcher;
    }
}

// Kotlin line 403
pub async fn query(receiver: EngineExecutionContext, selection_set: EngineSelectionSet) -> Sync { resolve_selection_set(selection_set, ResolveSelectionSetOptions::default) }

// Kotlin line 416
pub async fn mutation(receiver: EngineExecutionContext, selection_set: EngineSelectionSet) -> Sync { resolve_selection_set(selection_set, ResolveSelectionSetOptions::mutation) }
