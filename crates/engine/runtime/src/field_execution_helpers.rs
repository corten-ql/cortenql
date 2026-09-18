// Draft only. Source core/engine/runtime/src/main/kotlin/viaduct/engine/runtime/execution/FieldExecutionHelpers.kt
use std::collections::{HashMap, HashSet};
use vd_shared_deferred::deferred_extensions::as_deferred;
use vd_engine_api::engine_execution_context::EngineExecutionContext;
use vd_engine_api::engine_object_data::EngineObjectData;
use vd_engine_api::engine_selection_set::EngineSelectionSet;
use vd_engine_api::parent_managed_value::ParentManagedValue;
use vd_engine_api::parent_supplied_value::ParentSuppliedValue;
use vd_engine_api::required_selection_set::RequiredSelectionSet;
use vd_engine_api::resolution_policy::ResolutionPolicy;
use vd_engine_api::standard_resolution_value::StandardResolutionValue;
use vd_engine_api::variables_resolver::VariablesResolver;
use vd_engine_api::coordinate::gj;
use vd_engine_api::resolver_instrumentation_context::ResolverInstrumentationContext;
use crate::engine_result_local_context::EngineResultLocalContext;
use crate::fetched_value_with_extensions::FetchedValueWithExtensions;
use crate::mat_source::MatSource;
use crate::node_engine_object_data_impl::NodeEngineObjectDataImpl;
use crate::object_engine_result_impl::ObjectEngineResultImpl;
use crate::sync_engine_object_data_factory::SyncEngineObjectDataFactory;
use crate::value::Value;
use crate::field_fetching_exception::FieldFetchingException;
use crate::execution_observability_context::ExecutionObservabilityContext;
use crate::object_engine_result::ObjectEngineResult;
use vd_shared_graphql::parsed_selections::ParsedSelections;

// Kotlin line 69
pub fn oer_key(receiver: CollectedField, arguments: HashMap<String, Option<KotlinAny>>) -> Key { ObjectEngineResult::Key::new(field_name, alias, arguments) }

// Kotlin line 76
pub struct FieldExecutionHelpers {
    pub execution_step_info_factory: Inferred,
}

impl FieldExecutionHelpers {
    pub fn new() -> Self {
        Self { execution_step_info_factory: ExecutionStepInfoFactory::new() }
    }

    pub fn coordinate_of_field(&self, parameters: ExecutionParameters, field: CollectedField) -> FieldCoordinates {
        let object_type = parameters.execution_step_info.object_type;
        let field_name = field.field_name;
        return (todo!("translate BinaryExpression at Kotlin line 85")).gj;
    }

    pub fn is_engine_managed_field(&self, parameters: ExecutionParameters, field: CollectedField) -> bool { field.field_name == TypeNameMetaFieldDef::name || (field.field_name == "id".to_owned() && can_complete_node_id_early(parameters)) }

    fn can_complete_node_id_early(&self, parameters: ExecutionParameters) -> bool {
        let object_result = parameters.current_object_engine_result;
        let object_type = object_result.type_;
        if object_type.interfaces.todo!("translate CallExpression at Kotlin line 102") { return false };
        let ledger = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 105");
        if todo!("translate IsExpression at Kotlin line 106") && todo!("translate SafeQualifiedExpression at Kotlin line 106") == None { return false };
        let registry = parameters.engine_execution_context.dispatcher_registry;
        if registry.get_field_resolver_dispatcher(object_type.name, "id".to_owned()) != None { return false };
        if registry.get_field_checker_dispatcher(object_type.name, "id".to_owned()) != None { return false };
        return true;
    }

    pub fn prepare_field_data_fetcher(&self, parameters: ExecutionParameters, data_fetching_environment_provider: Supplier<DataFetchingEnvironment>, data_fetcher: DataFetcher<KotlinAny>) -> FieldDataFetcher {
        let field_definition = parameters.execution_step_info.field_definition;
        return FieldDataFetcher::new(field_definition, data_fetcher, InstrumentationFieldFetchParameters::new(parameters.execution_context_with_local_context, data_fetching_environment_provider, parameters.gj_parameters, todo!("translate IsExpression at Kotlin line 132")));
    }

    pub fn instrument_data_fetcher(&self, parameters: ExecutionParameters, field_data_fetcher: FieldDataFetcher) -> DataFetcher<KotlinAny> { parameters.instrumentation.instrument_data_fetcher(field_data_fetcher.data_fetcher, field_data_fetcher.instrumentation_parameters, parameters.execution_context.instrumentation_state) }

    pub fn execute_data_fetcher(&self, parameters: ExecutionParameters, field_definition: GraphQLFieldDefinition, data_fetching_environment: Supplier<DataFetchingEnvironment>, data_fetcher: DataFetcher<KotlinAny>) -> Value<Option<KotlinAny>> { todo!("translate TryExpression at Kotlin line 155") }

    pub fn data_fetcher_result_to_value(&self, field: CollectedField, parameters: ExecutionParameters, value: Option<KotlinAny>, error: Option<KotlinError>) -> Value<FetchedValueWithExtensions> {
        if error != None {
            return Value::from_throwable(FieldFetchingException::wrap_with_path_and_location(error, parameters.path, field.source_location));
        };
        return Value::from_value(to_fetched_value_or_throw(parameters, value));
    }

    pub fn to_fetched_value_or_throw(&self, parameters: ExecutionParameters, result: Option<KotlinAny>) -> FetchedValueWithExtensions {
        todo!("translate CallExpression at Kotlin line 196");
        if todo!("translate IsExpression at Kotlin line 199") {
            return FetchedValueWithExtensions::new(parameters.execution_context.value_unboxer.unbox(result), vec![], parameters.local_context, HashMap::new());
        };
        let local_context = todo!("translate SafeQualifiedExpression at Kotlin line 207").unwrap_or_else(|| parameters.local_context);
        let value = parameters.execution_context.value_unboxer.unbox(result.data);
        return FetchedValueWithExtensions::new(value, result.errors, local_context, result.extensions.unwrap_or_else(|| HashMap::new()));
    }

    pub fn unwrap_resolution_value(&self, data: Option<KotlinAny>, resolution_policy: ResolutionPolicy) -> UnwrappedResolutionValue { todo!("translate WhenExpression at Kotlin line 218") }

    pub fn with_materialization_selection_set(&self, original_field: CollectedField, original_parameters: ExecutionParameters, selection_set: SelectionSet) -> CollectedField {
        let ast_selection_set = materialization_selection_set(original_parameters.execution_step_info.field_definition.type_, selection_set);
        let field_with_resolved_variables = VariableInliner::new(original_parameters)::shallow_inline(original_field);
        let occurrences = field_with_resolved_variables.occurrences.todo!("translate CallExpression at Kotlin line 242");
        return field_with_resolved_variables.with_occurrences(occurrences);
    }

    pub fn materialization_selection_set(&self, field_type: GraphQLOutputType, selection_set: SelectionSet) -> GJSelectionSet { selection_set.to_ast_selection_set(GraphQLTypeUtil::unwrap_all(field_type)::name) }

    pub fn to_materialized_object_data(&self, parameters: ExecutionParameters, data: Option<KotlinAny>, member_indices: Vec<i32>) -> Option<EngineObjectData> { todo!("translate WhenExpression at Kotlin line 263") }

    fn member_source(&self, source: Option<KotlinAny>, member_indices: Vec<i32>, parameters: ExecutionParameters) -> Option<KotlinAny> {
        let mut current = source;
        todo!("translate ForExpression at Kotlin line 287");
        return current;
    }

    fn field_coordinate(&self) -> String { todo!("translate StringTemplateExpression at Kotlin line 313") }

    pub fn build_oer_key_for_field(&self, parameters: ExecutionParameters, field: CollectedField) -> Key { field.oer_key(parameters.execution_step_info.arguments) }

    pub fn engine_selection_set(&self, ctx: EngineExecutionContext) -> Option<EngineSelectionSet> { engine_selection_set(todo!("translate PostfixExpression at Kotlin line 326").as_execution_parameters(), ctx) }

    pub fn engine_selection_set(&self, parameters: ExecutionParameters) -> Option<EngineSelectionSet> { engine_selection_set(parameters, parameters.engine_execution_context) }

    pub fn engine_selection_set(&self, parameters: ExecutionParameters, projection_type: GraphQLCompositeType, selection_set: SelectionSet, fragments: Fragments, query_plan: QueryPlan) -> EngineSelectionSet { ExecutionSelectionSet::create(parameters.engine_execution_context.active_schema, projection_type.name, selection_set, fragments, parameters.coerced_variables.to_map(), parameters.execution_context.graph_ql_context, parameters.execution_context.locale, query_plan, parameters.engine_execution_context.field_rss_origin_filtering_kill_switch_enabled, parameters.constants.collect_fields) }

    fn engine_selection_set(&self, parameters: ExecutionParameters, engine_execution_context: EngineExecutionContext) -> Option<EngineSelectionSet> {
        let field = require_not_null(parameters.field);
        if engine_execution_context.mat_resolution_enabled {
            let projection_type = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 359").unwrap_or_else(|| return None);
            return engine_selection_set(parameters, projection_type, field.selection_set.unwrap_or_else(|| QueryPlan::selection_set::empty(projection_type)), parameters.query_plan.fragments, parameters.query_plan);
        };
        let unwrapped_type = GraphQLTypeUtil::unwrap_all(parameters.execution_step_info.type_);
        if todo!("translate IsExpression at Kotlin line 372") { return None };
        let type_name = (todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 373")).name;
        let selections = field.merged_field.fields.todo!("translate CallExpression at Kotlin line 375").todo!("translate CallExpression at Kotlin line 376").let_(todo!("translate CallableReferenceExpression at Kotlin line 377"));
        let field_scope = engine_execution_context.field_scope;
        let variables = field_scope.variables.todo!("translate CallExpression at Kotlin line 379");
        return engine_execution_context.engine_selection_set_factory.engine_selection_set(ParsedSelections::new(type_name, selections, field_scope.fragments), variables);
    }

    pub fn build_data_fetching_environment(&self, parameters: ExecutionParameters, field: CollectedField, current_oer: ObjectEngineResultImpl) -> DataFetchingEnvironment {
        let merged_field = todo!("translate CallExpression at Kotlin line 406");
        let field_def = parameters.execution_step_info.field_definition;
        let exec_step_info_supplier = todo!("translate LambdaExpression at Kotlin line 410");
        let argument_values_supplier = todo!("translate LambdaExpression at Kotlin line 411");
        let normalized_field_supplier = get_normalized_field(parameters.execution_context, parameters.gj_parameters, exec_step_info_supplier);
        let normalized_variable_values_supplier = todo!("translate LambdaExpression at Kotlin line 413");
        let field_collector = DataFetchingFieldSelectionSetImpl::new_collector(parameters.graph_ql_schema, field_def.type_, normalized_field_supplier);
        let query_directives = QueryDirectivesImpl::new(merged_field, parameters.graph_ql_schema, parameters.coerced_variables, normalized_variable_values_supplier, parameters.execution_context.graph_ql_context, parameters.execution_context.locale);
        let field_resolver_metadata = todo!("translate SafeQualifiedExpression at Kotlin line 430");
        let local_context = parameters.local_context.todo!("translate CallExpression at Kotlin line 433");
        let dfe = DataFetchingEnvironmentImpl::new_data_fetching_environment(parameters.execution_context)::source(parameters.source)::local_context(local_context)::arguments(argument_values_supplier)::field_definition(field_def)::merged_field(merged_field)::field_type(field_def.type_)::execution_step_info(exec_step_info_supplier)::parent_type(current_oer.type_)::selection_set(field_collector)::query_directives(query_directives)::build();
        let updated_engine_exec_ctx = parameters.engine_execution_context.copy();
        return ViaductDataFetchingEnvironmentImpl::new(dfe, updated_engine_exec_ctx);
    }

    pub fn find_rss_query_plan(&self, rss: RequiredSelectionSet, engine_execution_context: EngineExecutionContext) -> QueryPlan { find_rss_query_plan(rss.id, todo!("translate PostfixExpression at Kotlin line 480").as_execution_parameters()) }

    pub fn find_rss_query_plan(&self, required_selection_set_id: Id, execution_parameters: ExecutionParameters) -> QueryPlan { todo!("translate CallExpression at Kotlin line 486") }

    pub fn create_execution_step_info(&self, code_registry: GraphQLCodeRegistry, execution_context: ExecutionContext, coerced_variables: CoercedVariables, field: MergedField, path: ResultPath, parent_execution_step_info: ExecutionStepInfo, field_definition: GraphQLFieldDefinition, field_container: Option<GraphQLObjectType>) -> ExecutionStepInfo {
        let field_type = field_definition.type_;
        let arguments: Supplier<ImmutableMapWithNullValues<String, KotlinAny>> = if field_definition.arguments.is_empty() {
            todo!("translate CallExpression at Kotlin line 503");
        } else {
            get_argument_values(code_registry, execution_context, coerced_variables, field_definition, field);
        };
        return ExecutionStepInfo::new_execution_step_info()::type_(field_type)::field_definition(field_definition)::field_container(field_container)::field(field)::path(path)::parent_info(parent_execution_step_info)::arguments(arguments)::build();
    }

    pub fn resolve_field_arguments(&self, code_registry: GraphQLCodeRegistry, field_definition: GraphQLFieldDefinition, field: MergedField, coerced_variables: CoercedVariables, graph_ql_context: GraphQLContext, locale: Locale) -> ImmutableMapWithNullValues<String, KotlinAny> { if field_definition.arguments.is_empty() {
        ImmutableMapWithNullValues::HashMap::new();
    } else {
        ImmutableMapWithNullValues::copy_of(ValuesResolver::get_argument_values(code_registry, field_definition.arguments, field.arguments, coerced_variables, graph_ql_context, locale));
    } }

    fn get_argument_values(&self, code_registry: GraphQLCodeRegistry, execution_context: ExecutionContext, coerced_variables: CoercedVariables, field_definition: GraphQLFieldDefinition, field: MergedField) -> Supplier<ImmutableMapWithNullValues<String, KotlinAny>> { FpKit::todo!("translate CallExpression at Kotlin line 555") }

    fn get_normalized_field(&self, execution_context: ExecutionContext, parameters: ExecutionStrategyParameters, execution_step_info: Supplier<ExecutionStepInfo>) -> Supplier<ExecutableNormalizedField> {
        let normalized_query = execution_context.normalized_query_tree;
        return FpKit::todo!("translate CallExpression at Kotlin line 572");
    }

    pub fn collect_fields(&self, object_type: GraphQLObjectType, parameters: ExecutionParameters) -> Result {
        let incremental_execution_enabled = parameters.engine_execution_context.incremental_execution_enabled;
        let parent_field = parameters.field;
        return if incremental_execution_enabled && todo!("translate IsExpression at Kotlin line 594") && parent_field != None {
            let collect_subfields = if todo!("translate BinaryExpression at Kotlin line 595") {
                parameters.constants.cached_collect_subfields;
            } else {
                parameters.constants.default_collect_subfields;
            };
            collect_subfields(parameters.engine_execution_context.active_schema, object_type, parent_field.occurrences, parameters.coerced_variables, parameters.query_plan.fragments, parameters.engine_execution_context.field_rss_origin_filtering_kill_switch_enabled, incremental_execution_enabled);
        } else {
            parameters.constants.collect_fields(parameters.engine_execution_context.active_schema, parameters.selection_set, parameters.coerced_variables, object_type, parameters.query_plan.fragments, parameters.engine_execution_context.field_rss_origin_filtering_kill_switch_enabled, incremental_execution_enabled, None);
        };
    }

    pub async fn resolve_variables(&self, plan: QueryPlan, arguments: HashMap<String, Option<KotlinAny>>, current_engine_data: ObjectEngineResult, query_engine_data: ObjectEngineResult, engine_execution_context: EngineExecutionContext, graph_ql_context: GraphQLContext, locale: Locale, instrumentation_context: Option<ResolverInstrumentationContext>) -> CoercedVariables { resolve_variables(plan.variable_definitions, plan.variables_resolvers, arguments, current_engine_data, query_engine_data, engine_execution_context, graph_ql_context, locale, instrumentation_context) }

    pub async fn resolve_query_plan_variables(&self, plan: QueryPlan, arguments: HashMap<String, Option<KotlinAny>>, current_engine_data: ObjectEngineResult, query_engine_data: ObjectEngineResult, engine_execution_context: EngineExecutionContext, graph_ql_context: GraphQLContext, locale: Locale) -> CoercedVariables { resolve_variables(plan, arguments, current_engine_data, query_engine_data, engine_execution_context, graph_ql_context, locale) }

    pub async fn resolve_rss_variables(&self, arguments: HashMap<String, Option<KotlinAny>>, current_engine_data: ObjectEngineResult, query_engine_data: ObjectEngineResult, engine_execution_context: EngineExecutionContext, graph_ql_context: GraphQLContext, locale: Locale, query_plan: QueryPlan) -> CoercedVariables { resolve_variables(query_plan, arguments, current_engine_data, query_engine_data, engine_execution_context, graph_ql_context, locale) }

    async fn resolve_variables(&self, variable_definitions: Vec<VariableDefinition>, variables_resolvers: Vec<VariablesResolver>, arguments: HashMap<String, Option<KotlinAny>>, current_engine_data: ObjectEngineResult, query_engine_data: ObjectEngineResult, engine_execution_context: EngineExecutionContext, graph_ql_context: GraphQLContext, locale: Locale, instrumentation_context: Option<ResolverInstrumentationContext>) -> CoercedVariables { variables_resolvers.todo!("translate CallExpression at Kotlin line 702").todo!("translate CallExpression at Kotlin line 745") }
}

// Kotlin line 756
#[derive(Debug, Clone, PartialEq)]
pub struct FieldDataFetcher {
    pub field_definition: GraphQLFieldDefinition,
    pub data_fetcher: DataFetcher<KotlinAny>,
    pub instrumentation_parameters: InstrumentationFieldFetchParameters,
}

impl FieldDataFetcher {
    pub fn new(field_definition: GraphQLFieldDefinition, data_fetcher: DataFetcher<KotlinAny>, instrumentation_parameters: InstrumentationFieldFetchParameters) -> Self {
        Self { field_definition, data_fetcher, instrumentation_parameters }
    }
}

// Kotlin line 763
#[derive(Debug, Clone, PartialEq)]
pub struct UnwrappedResolutionValue {
    pub value: Option<KotlinAny>,
    pub resolution_policy: ResolutionPolicy,
}

impl UnwrappedResolutionValue {
    pub fn new(value: Option<KotlinAny>, resolution_policy: ResolutionPolicy) -> Self {
        Self { value, resolution_policy }
    }
}
