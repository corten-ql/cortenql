// Draft only. Source core/engine/wiring/src/main/kotlin/viaduct/engine/EngineImpl.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::engine_graph_ql_java_compat::EngineGraphQLJavaCompat;
use vd_engine_api::complete_selection_set_options::CompleteSelectionSetOptions;
use vd_engine_api::engine::Engine;
use vd_engine_api::engine_execution_context::EngineExecutionContext;
use vd_engine_api::engine_object_data::EngineObjectData;
use vd_engine_api::engine_schema::EngineSchema;
use vd_engine_api::engine_selection_set::EngineSelectionSet;
use vd_engine_api::execution_attribution::ExecutionAttribution;
use vd_engine_api::execution_input::ExecutionInput;
use vd_engine_api::engine_schema::FullSchema;
use vd_engine_api::required_selection_set::RequiredSelectionSet;
use vd_engine_api::resolve_root_field_reference_options::ResolveRootFieldReferenceOptions;
use vd_engine_api::resolve_selection_set_options::ResolveSelectionSetOptions;
use vd_engine_api::subquery_execution_exception::SubqueryExecutionException;
use vd_engine_api::chained_modern_gj_instrumentation::ChainedModernGJInstrumentation;
use vd_engine_api::viaduct_modern_gj_instrumentation::ViaductModernGJInstrumentation;
use vd_engine_api::resolver_instrumentation_context::ResolverInstrumentationContext;
use vd_engine_api::coroutine_interop::CoroutineInterop;
use vd_engine_runtime::dispatcher_registry::DispatcherRegistry;
use vd_engine_runtime::engine_execution_context_impl::EngineExecutionContextFactory;
use vd_engine_runtime::engine_execution_context_impl::EngineExecutionContextImpl;
use vd_engine_runtime::object_engine_result_impl::ObjectEngineResultImpl;
use vd_engine_runtime::engine_execution_context_impl::SelectionSetCompletionEngine;
use vd_engine_runtime::subquery_instrumentation_engine::SubqueryInstrumentationEngine;
use vd_engine_runtime::sync_engine_object_data_factory::SyncEngineObjectDataFactory;
use vd_engine_runtime::composite_local_context::CompositeLocalContext;
use vd_engine_runtime::access_check_runner::AccessCheckRunner;
use vd_engine_runtime::execution_parameters::ChildQueryPlanTarget;
use vd_engine_runtime::execution_mode::ExecutionMode;
use vd_engine_runtime::execution_parameters::ExecutionParameters;
use vd_engine_runtime::field_completer::FieldCompleter;
use vd_engine_runtime::field_execution_helpers::FieldExecutionHelpers;
use vd_engine_runtime::field_resolver::FieldResolver;
use vd_engine_runtime::query_plan::QueryPlan;
use vd_engine_runtime::query_plan_factory::QueryPlanFactory;
use vd_engine_runtime::viaduct_execution_strategy::ViaductExecutionStrategy;
use vd_engine_runtime::wrapped_coroutine_execution_strategy::WrappedCoroutineExecutionStrategy;
use vd_engine_runtime::execution_handle_extensions::as_execution_parameters;
use vd_engine_runtime::object_engine_result_impl::fetch_field_result_for_resolver;
use vd_engine_runtime::graph_ql_java_config::GraphQLJavaConfig;
use vd_engine_runtime::resolver_data_fetcher_instrumentation::ResolverDataFetcherInstrumentation;
use vd_engine_runtime::scope_instrumentation::ScopeInstrumentation;
use vd_engine_runtime::tagged_metric_instrumentation::TaggedMetricInstrumentation;
use vd_engine_runtime::object_engine_result::ObjectEngineResult;
use vd_engine_runtime::incremental_directive_validation::IncrementalDirectiveValidation;

// Kotlin line 65
pub struct EngineImpl {
    config: EngineConfiguration,
    pub dispatcher_registry: DispatcherRegistry,
    pub schema: EngineSchema,
    pub document_provider: PreparsedDocumentProvider,
    full_schema: FullSchema,
    query_plan_factory: QueryPlanFactory,
    coroutine_interop: CoroutineInterop,
    airbnb_bypass_policy_check_during_completion: bool,
    data_fetcher_exception_handler: DataFetcherExceptionHandler,
    meter_registry: Option<MeterRegistry>,
    additional_instrumentation: Option<Instrumentation>,
// REVIEW excluded engine selector:     flag_manager: FlagManager,
    pub supports_incremental_execution: bool,
    resolver_data_fetcher_instrumentation: Inferred,
    instrumentation: Inferred,
    access_check_runner: Inferred,
    field_resolver: Inferred,
    field_completer: Inferred,
    viaduct_execution_strategy_factory: Inferred,
    query_execution_strategy: Inferred,
    mutation_execution_strategy: Inferred,
    subscription_execution_strategy: Inferred,
    graphql: Inferred,
    engine_execution_context_factory: Inferred,
}

impl EngineImpl {
    pub fn new(config: EngineConfiguration, dispatcher_registry: DispatcherRegistry, schema: EngineSchema, document_provider: PreparsedDocumentProvider, full_schema: FullSchema, query_plan_factory: QueryPlanFactory) -> Self {
// REVIEW excluded engine selector:         Self { config, dispatcher_registry, schema, document_provider, full_schema, query_plan_factory, coroutine_interop: config.coroutine_interop, airbnb_bypass_policy_check_during_completion: config.airbnb_bypass_policy_check_during_completion, data_fetcher_exception_handler: config.data_fetcher_exception_handler, meter_registry: config.meter_registry, additional_instrumentation: config.additional_instrumentation, flag_manager: config.flag_manager, supports_incremental_execution: true, resolver_data_fetcher_instrumentation: ResolverDataFetcherInstrumentation::new(dispatcher_registry, config.resolver_instrumentation, self.coroutine_interop, config.tenant_name_resolver), instrumentation: todo!("translate CallExpression at Kotlin line 90"), access_check_runner: AccessCheckRunner::new(self.coroutine_interop), field_resolver: FieldResolver::new(self.access_check_runner, self.coroutine_interop), field_completer: FieldCompleter::new(self.data_fetcher_exception_handler, self.airbnb_bypass_policy_check_during_completion), viaduct_execution_strategy_factory: ViaductExecutionStrategy::factory::Impl::new(self.data_fetcher_exception_handler, ExecutionParameters::Factory::new(query_plan_factory), self.access_check_runner, self.coroutine_interop, self.airbnb_bypass_policy_check_during_completion), query_execution_strategy: WrappedCoroutineExecutionStrategy::new(self.viaduct_execution_strategy_factory.create(false), self.coroutine_interop, self.data_fetcher_exception_handler), mutation_execution_strategy: WrappedCoroutineExecutionStrategy::new(self.viaduct_execution_strategy_factory.create(true), self.coroutine_interop, self.data_fetcher_exception_handler), subscription_execution_strategy: WrappedCoroutineExecutionStrategy::new(self.viaduct_execution_strategy_factory.create(true), self.coroutine_interop, self.data_fetcher_exception_handler), graphql: GraphQL::new_graph_ql(schema.schema)::preparsed_document_provider(IntrospectionRestrictingPreparsedDocumentProvider::new(IncrementalDirectiveValidation::new(document_provider, schema)))::query_execution_strategy(self.query_execution_strategy)::mutation_execution_strategy(self.mutation_execution_strategy)::subscription_execution_strategy(self.subscription_execution_strategy)::instrumentation(self.instrumentation)::build(), engine_execution_context_factory: EngineExecutionContextFactory::new(full_schema, dispatcher_registry, self.resolver_data_fetcher_instrumentation, self.flag_manager, self, config.global_id_codec, self.meter_registry, config.field_selectivity_provider, config.resolver_error_reporter, config.materialized_field_value_reader) }
    }

    pub fn get_graph_ql(&self) -> GraphQL {
        return self.graphql;
    }

    pub async fn execute(&self, execution_input: ExecutionInput, incremental_execution: bool) -> ExecutionResult {
        let gj_execution_input = mk_gj_execution_input(execution_input, incremental_execution);
        return self.graphql.execute_async(gj_execution_input).await_();
    }

    pub async fn resolve_selection_set(&self, execution_handle: ExecutionHandle, selection_set: EngineSelectionSet, options: ResolveSelectionSetOptions) -> Sync { resolve_selection_set(execution_handle, selection_set, options, None, None) }

    pub async fn resolve_selection_set(&self, execution_handle: ExecutionHandle, selection_set: EngineSelectionSet, options: ResolveSelectionSetOptions, instrumentation_context: Option<ResolverInstrumentationContext>) -> Sync { resolve_selection_set(execution_handle, selection_set, options, instrumentation_context, None) }

    async fn resolve_selection_set(&self, execution_handle: ExecutionHandle, selection_set: EngineSelectionSet, options: ResolveSelectionSetOptions, instrumentation_context: Option<ResolverInstrumentationContext>, target_result: Option<ObjectEngineResultImpl>) -> Sync {
        let subquery_execution = execute_selection_set(execution_handle, selection_set, options, target_result);
        let error_message = todo!("translate StringTemplateExpression at Kotlin line 217");
        return SyncEngineObjectDataFactory::resolve(subquery_execution.target_oer, error_message, selection_set, instrumentation_context);
    }

    pub async fn resolve_root_field_reference(&self, execution_handle: ExecutionHandle, root_field_path: Vec<String>, arguments: HashMap<String, Option<KotlinAny>>, selection_set: EngineSelectionSet, options: ResolveRootFieldReferenceOptions) -> Option<EngineObjectData> {
        todo!("translate CallExpression at Kotlin line 234");
        let parent_params = execution_handle.as_execution_parameters().with_caller(options.caller);
        let namespace_prefix = root_field_path.drop_last(1);
        let namespace_parent_result = materialize_namespace_prefix(parent_params, parent_params, namespace_prefix, options.attribution);
        let variables = selection_set.variables.to_mutable_map();
        let mut leaf_arguments = arguments.to_sorted_map().entries.todo!("translate CallExpression at Kotlin line 245");
        let argument_list = todo!("translate SafeQualifiedExpression at Kotlin line 253").or_empty();
        let leaf_selections_text = selection_set.print_as_field_set();
        let leaf_selection = parent_params.engine_execution_context.engine_selection_set_factory.engine_selection_set(namespace_parent_result.type_.name, todo!("translate StringTemplateExpression at Kotlin line 258") + todo!("translate StringTemplateExpression at Kotlin line 259"), variables);
        let leaf_root_params = parameters_for_selection_set(parent_params, leaf_selection, options.attribution, ChildQueryPlanTarget::ExplicitObjectResult::new(namespace_parent_result));
        let leaf_field_plan = FieldExecutionHelpers::collect_fields(namespace_parent_result.type_, leaf_root_params)::collected_fields_map::values::single();
        let leaf_params = leaf_root_params.for_field(namespace_parent_result.type_, leaf_field_plan);
        let result = self.field_resolver.resolve_shallow_field_result(leaf_params, leaf_field_plan);
        let source = result.original_source.unwrap_or_else(|| return None);
        todo!("translate CallExpression at Kotlin line 278");
        return source;
    }

    async fn materialize_namespace_prefix(&self, execution_handle: ExecutionHandle, parent_params: ExecutionParameters, namespace_prefix: Vec<String>, attribution: ExecutionAttribution) -> ObjectEngineResultImpl {
        if namespace_prefix.is_empty() {
            return parent_params.query_engine_result;
        };
        let nested_selection = namespace_prefix.as_reversed().todo!("translate CallExpression at Kotlin line 301");
        let prefix_selection_set = parent_params.engine_execution_context.engine_selection_set_factory.engine_selection_set(self.full_schema.schema.query_type.name, nested_selection, HashMap::new());
        resolve_selection_set(execution_handle, prefix_selection_set, ResolveSelectionSetOptions::new(attribution), None, parent_params.query_engine_result);
        return parent_params.query_engine_result.require_namespace_result(namespace_prefix);
    }

    async fn require_namespace_result(&self, path: Vec<String>) -> ObjectEngineResultImpl {
        let mut current = self;
        path.todo!("translate CallExpression at Kotlin line 330");
        return current;
    }

    async fn execute_selection_set(&self, execution_handle: ExecutionHandle, selection_set: EngineSelectionSet, options: ResolveSelectionSetOptions, target_result: Option<ObjectEngineResultImpl>) -> SubqueryExecution {
        let parent_params = execution_handle.as_execution_parameters();
        let root_type: GraphQLObjectType = todo!("translate WhenExpression at Kotlin line 358");
        if selection_set.type_ != root_type.name {
            todo!("map exception to Result at Kotlin line 366");
        };
        let target_oer = target_result.unwrap_or_else(|| ObjectEngineResultImpl::new_for_type(root_type));
        let query_oer = todo!("translate WhenExpression at Kotlin line 376");
        let selection_params = parameters_for_selection_set(parent_params, selection_set, options.attribution, ChildQueryPlanTarget::IsolatedRootResults::new(target_oer, query_oer));
        todo!("translate TryExpression at Kotlin line 390");
        return SubqueryExecution::new(target_oer);
    }

    async fn parameters_for_selection_set(&self, parent_params: ExecutionParameters, selection_set: EngineSelectionSet, attribution: ExecutionAttribution, target: ChildQueryPlanTarget) -> ExecutionParameters { todo!("translate TryExpression at Kotlin line 412") }

    pub async fn complete_selection_set(&self, execution_handle: ExecutionHandle, selection_set: RequiredSelectionSet, target_result: Option<ObjectEngineResult>, arguments: HashMap<String, Option<KotlinAny>>, options: CompleteSelectionSetOptions) -> ExecutionResult {
        let parent_params = execution_handle.as_execution_parameters();
        let target_oer: Option<ObjectEngineResultImpl> = todo!("translate WhenExpression at Kotlin line 437");
        if target_oer != None {
            let rss_type_name = selection_set.selections.type_name;
            let oer_type = target_oer.type_;
            let rss_type = self.full_schema.schema.get_type(rss_type_name);
            let compatible = todo!("translate WhenExpression at Kotlin line 450");
            if !compatible {
                todo!("map exception to Result at Kotlin line 456");
            };
        };
        let eec_impl = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 464");
        let child_params = todo!("translate TryExpression at Kotlin line 466");
        let completion_result = todo!("translate CallExpression at Kotlin line 501");
        return ViaductExecutionStrategy::build_execution_result(completion_result, child_params.error_accumulator.to_list());
    }

    fn query_plan_parameters(&self) -> Inferred { QueryPlan::Parameters::new(self.full_schema, self.dispatcher_registry, self.dispatcher_registry) }

    fn mk_gj_execution_input(&self, execution_input: ExecutionInput, incremental_execution: bool) -> GJExecutionInput {
        let execution_input_builder = GJExecutionInput::new_execution_input()::execution_id(ExecutionId::generate())::query(execution_input.operation_text);
        todo!("translate SafeQualifiedExpression at Kotlin line 534");
        execution_input_builder.variables(execution_input.variables);
        let local_context = CompositeLocalContext::with_contexts(self.engine_execution_context_factory.create(self.schema, execution_input.request_context, incremental_execution));
        todo!("translate AnnotatedExpression at Kotlin line 540");
    }

    pub fn create_engine_execution_context(&self, request_context: Option<KotlinAny>, incremental_execution: bool) -> EngineExecutionContext {
        return self.engine_execution_context_factory.create(self.schema, request_context, incremental_execution);
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct EngineImpl_SubqueryExecution {
    pub target_oer: ObjectEngineResultImpl,
}

impl EngineImpl_SubqueryExecution {
    pub fn new(target_oer: ObjectEngineResultImpl) -> Self {
        Self { target_oer }
    }
}
