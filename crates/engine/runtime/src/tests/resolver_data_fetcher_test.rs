// Draft only. Source core/engine/runtime/src/test/kotlin/viaduct/engine/runtime/execution/ResolverDataFetcherTest.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::caller::Caller;
use vd_engine_api::engine_execution_context::EngineExecutionContext;
use vd_engine_api::engine_object_data::EngineObjectData;
use vd_engine_api::engine_object_data_builder::EngineObjectDataBuilder;
use vd_engine_api::engine_schema::EngineSchema;
use vd_engine_api::engine_selection_set::EngineSelectionSet;
use vd_engine_api::selection_set_variable::FromArgumentVariable;
use vd_engine_api::required_selection_set::RequiredSelectionSet;
use vd_engine_api::variables_resolver::VariablesResolver;
use vd_engine_api::viaduct_tenant_name_context::ViaductTenantNameContext;
use vd_engine_api::resolver_instrumentation_context::ResolverInstrumentationContext;
use vd_engine_api::tests::mocks::FieldUnbatchedResolverFn;
use vd_engine_api::tests::mocks::MockFieldUnbatchedResolverExecutor;
use vd_engine_api::tests::mocks::MockSchema;
use vd_engine_api::tests::mocks::create_engine_selection_set;
use vd_engine_api::selections_parser::SelectionsParser;
use vd_engine_api::field_resolver_executor::FieldResolverExecutor;
use crate::engine_execution_context_impl::EngineExecutionContextImpl;
use crate::engine_result_local_context::EngineResultLocalContext;
use crate::field_resolution_result::FieldResolutionResult;
use crate::field_resolver_dispatcher_impl::FieldResolverDispatcherImpl;
use crate::object_engine_result_impl::ObjectEngineResultImpl;
use crate::object_root_field_reference::ObjectRootFieldReference;
use vd_engine_api::query_plan_execution_condition::QueryPlanExecutionCondition;
use crate::sync_proxy_engine_object_data::SyncProxyEngineObjectData;
use crate::value::Value;
use crate::composite_local_context::CompositeLocalContext;
use crate::tests::schema_utils::create_schema;
use vd_engine_api::viaduct_data_fetching_environment::ViaductDataFetchingEnvironment;
use crate::tests::context_mocks::ContextMocks;
use crate::object_engine_result::ObjectEngineResult;
use crate::engine_selection_set_impl::EngineSelectionSetImpl;
use crate::projected_engine_selection_set::ProjectedEngineSelectionSet;
use vd_shared_graphql::parsed_selections::ParsedSelections;

// Kotlin line 69
pub struct ResolverDataFetcherTest {
    all_disabled_flags: Inferred,
    all_flag_sets: Inferred,
}

impl ResolverDataFetcherTest {
    pub fn new() -> Self {
        Self { all_disabled_flags: MockFlagManager::new(), all_flag_sets: vec![self.all_disabled_flags] }
    }

    pub fn test_resolving_with_null_object_selection_set(&self) { todo!("translate CallExpression at Kotlin line 249") }

    pub fn test_resolving_with_existing_object_selection_set(&self) { todo!("translate CallExpression at Kotlin line 267") }

    pub fn test_sync_value_getter_passes_sync_proxy_engine_object_data_as_object_value_to_resolver(&self) { todo!("translate CallExpression at Kotlin line 291") }

    pub fn resolver_receives_engine_selection_set_impl_when_mat_resolution_is_disabled(&self) { todo!("translate CallExpression at Kotlin line 331") }

    pub fn resolver_receives_execution_selection_set_when_mat_resolution_is_enabled(&self) { todo!("translate CallExpression at Kotlin line 348") }

    pub fn test_resolving_required_selections_with_from_argument_variables_all_flag_configurations(&self) { todo!("translate CallExpression at Kotlin line 365") }

    pub fn test_resolver_exception_propagation(&self) { todo!("translate CallExpression at Kotlin line 408") }

    pub fn tenant_name_context_is_set_during_resolver_execution(&self) { todo!("translate CallExpression at Kotlin line 426") }

    pub fn resolver_context_records_the_current_field_and_tenant(&self) { todo!("translate CallExpression at Kotlin line 448") }

    pub fn tenant_name_context_does_not_leak_after_resolver_execution(&self) { todo!("translate CallExpression at Kotlin line 479") }

    pub fn field_resolver_executor_selector_equality_works_with_projected_selection_sets(&self) {
        let schema = MockSchema::mk(todo!("translate StringTemplateExpression at Kotlin line 502").trim_indent());
        let projected_selections = create_engine_selection_set(SelectionsParser::parse("Node".to_owned(), "id ... on Test { bar }".to_owned()), schema, HashMap::new()).selection_set_for_type("Test".to_owned());
        assert!(todo!("translate IsExpression at Kotlin line 511"));
        let source_selections = (todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 513")).source_impl;
        let object_value = mockk();
        let query_value = mockk();
        let shared_object_getter: Box<dyn Fn() -> Sync> = todo!("translate LambdaExpression at Kotlin line 516");
        let shared_query_getter: Box<dyn Fn() -> Sync> = todo!("translate LambdaExpression at Kotlin line 517");
        let selector = FieldResolverExecutor::Selector::new(map_of(todo!("translate BinaryExpression at Kotlin line 519")), source_selections, shared_object_getter, shared_query_getter);
        let other = FieldResolverExecutor::Selector::new(map_of(todo!("translate BinaryExpression at Kotlin line 525")), projected_selections, shared_object_getter, shared_query_getter);
        assert_eq!(selector, other);
        assert_eq!(selector.hash_code(), other.hash_code());
    }
}

pub struct ResolverDataFetcherTest_Fixture {
    pub expected_result: Option<KotlinAny>,
    pub required_selection_set: Option<RequiredSelectionSet>,
    pub query_selection_set: Option<RequiredSelectionSet>,
// REVIEW excluded engine selector:     pub flag_manager: FlagManager,
    pub resolve_with_exception: bool,
    pub test_type: String,
    pub test_field: String,
    pub test_field_type: String,
    pub tenant_name_resolver: TenantNameResolver,
    pub resolver_fn: Option<FieldUnbatchedResolverFn>,
    pub schema: EngineSchema,
    pub test_type_object: GraphQLObjectType,
    pub execution_step_info: Option<ExecutionStepInfo>,
    pub resolver_ran: bool,
    pub last_received_object_value: Option<KotlinAny>,
    pub last_received_selection_set: Option<EngineSelectionSet>,
    pub captured_tenant_context: Option<ViaductTenantNameContext>,
    pub resolver_id: String,
    pub object_value: Inferred,
    pub executor: Inferred,
    pub resolver_data_fetcher: Inferred,
    pub delegate_data_fetching_environment: DataFetchingEnvironment,
    pub engine_result_local_context: Inferred,
    base_engine_execution_context_impl: Inferred,
    query_plan_parameters: Inferred,
    current_field: Inferred,
    current_query_plan: Inferred,
    indexed_rss_plans: Inferred,
    query_plan_index: QueryPlanIndex,
    execution_constants: Inferred,
    execution_handle: Inferred,
    pub engine_execution_context_impl: Inferred,
    pub data_fetching_environment: ViaductDataFetchingEnvironment,
}

impl ResolverDataFetcherTest_Fixture {
// REVIEW excluded engine selector:     pub fn new(expected_result: Option<KotlinAny>, required_selection_set: Option<RequiredSelectionSet>, query_selection_set: Option<RequiredSelectionSet>, flag_manager: FlagManager, resolve_with_exception: bool, test_type: String, test_field: String, test_field_type: String, tenant_name_resolver: TenantNameResolver, resolver_fn: Option<FieldUnbatchedResolverFn>) -> Self {
// REVIEW excluded engine selector:         Self { expected_result, required_selection_set, query_selection_set, flag_manager, resolve_with_exception, test_type, test_field, test_field_type, tenant_name_resolver, resolver_fn, schema: create_schema(todo!("translate StringTemplateExpression at Kotlin line 90").trim_indent()), test_type_object: self.schema.schema.get_object_type(test_type), execution_step_info: ExecutionStepInfo::new_execution_step_info()::type_(self.schema.schema.get_type_as(test_field_type))::field_definition(self.test_type_object.get_field(test_field))::field_container(self.test_type_object)::path(ResultPath::parse(format!("/{}", test_field)))::build(), resolver_ran: false, last_received_object_value: None, last_received_selection_set: None, captured_tenant_context: None, resolver_id: format!("{}.{}", test_type, test_field), object_value: EngineObjectDataBuilder::from(self.test_type_object)::put(test_field, expected_result)::build(), executor: if resolve_with_exception {
        TestFieldUnbatchedResolverExecutor::new(required_selection_set, query_selection_set, self.resolver_id, todo!("translate LambdaExpression at Kotlin line 123"));
    } else {
        TestFieldUnbatchedResolverExecutor::new(required_selection_set, query_selection_set, self.resolver_id, resolver_fn.unwrap_or_else(|| todo!("translate LambdaExpression at Kotlin line 130")));
// REVIEW excluded engine selector:     }, resolver_data_fetcher: ResolverDataFetcher::new(test_type, test_field, FieldResolverDispatcherImpl::new(self.executor), tenant_name_resolver), delegate_data_fetching_environment: mockk(), engine_result_local_context: EngineResultLocalContext::new(ObjectEngineResultImpl::new_for_type(self.schema.schema.query_type), ObjectEngineResultImpl::new_for_type(self.test_type_object), ObjectEngineResultImpl::new_for_type(self.schema.schema.query_type), None, None), base_engine_execution_context_impl: ContextMocks::new(self.schema, flag_manager)::engine_execution_context_impl, query_plan_parameters: QueryPlan::Parameters::new(self.schema, self.base_engine_execution_context_impl.dispatcher_registry, self.base_engine_execution_context_impl.dispatcher_registry), current_field: mk_collected_field(test_field, None, MergedField::new_merged_field()::add_field(GJField::new_field(test_field)::build())::build(), vec![], FieldTypeChildPlans::empty, self.schema.schema), current_query_plan: QueryPlan::new(QueryPlan::SelectionSet::new(self.test_type_object, self.current_field.to_query_plan_fields()), QueryPlan::fragments::empty, vec![], vec![], QueryPlanIndex::empty(), QueryPlanExecutionCondition::always_execute, vec![]), indexed_rss_plans: list_of_not_null(required_selection_set, query_selection_set).flat_map(todo!("translate CallableReferenceExpression at Kotlin line 192")).todo!("translate CallExpression at Kotlin line 193"), query_plan_index: self.indexed_rss_plans.entries.todo!("translate CallExpression at Kotlin line 202"), execution_constants: ExecutionParameters::Constants::new(mockk(true), self.engine_result_local_context.root_engine_result, todo!("translate LambdaExpression at Kotlin line 209"), EmptyCoroutineContext, mockk()), execution_handle: mockk(), engine_execution_context_impl: self.base_engine_execution_context_impl.todo!("translate CallExpression at Kotlin line 214"), data_fetching_environment: ViaductDataFetchingEnvironmentImpl::new(self.delegate_data_fetching_environment, self.engine_execution_context_impl.copy()) }
    }

    fn all_required_selection_sets(&self, rss: RequiredSelectionSet) -> Vec<RequiredSelectionSet> { vec![rss] + rss.variables_resolvers.todo!("translate CallExpression at Kotlin line 187") }
}

// Kotlin line 536
pub struct TestFieldUnbatchedResolverExecutor {
    pub object_selection_set: Option<RequiredSelectionSet>,
    pub query_selection_set: Option<RequiredSelectionSet>,
    pub resolver_id: String,
    pub unbatched_resolve_fn: FieldUnbatchedResolverFn,
    pub last_received_local_context: Option<EngineExecutionContextImpl>,
}

impl TestFieldUnbatchedResolverExecutor {
    pub fn new(object_selection_set: Option<RequiredSelectionSet>, query_selection_set: Option<RequiredSelectionSet>, resolver_id: String, unbatched_resolve_fn: FieldUnbatchedResolverFn) -> Self {
        Self { object_selection_set, query_selection_set, resolver_id, unbatched_resolve_fn, last_received_local_context: None }
    }

    pub async fn batch_resolve(&self, selectors: Vec<Selector>, context: EngineExecutionContext, instrumentation_context: Option<ResolverInstrumentationContext>) -> HashMap<Selector, Result<Option<KotlinAny>>> {
        self.last_received_local_context = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 555");
        return todo!("translate SuperExpression at Kotlin line 556").batch_resolve(selectors, context, instrumentation_context);
    }
}

// Kotlin line 560
fn put_resolved_int(receiver: ObjectEngineResultImpl, field_name: String, value: i32, arguments: HashMap<String, Option<KotlinAny>>) -> Inferred { put_resolved_value(field_name, value, arguments) }

// Kotlin line 566
fn put_resolved_value(receiver: ObjectEngineResultImpl, field_name: String, value: Option<KotlinAny>, arguments: HashMap<String, Option<KotlinAny>>) {
    todo!("translate CallExpression at Kotlin line 571");
}

// Kotlin line 588
fn put_resolved_object(receiver: ObjectEngineResultImpl, field_name: String, value: ObjectEngineResultImpl, arguments: HashMap<String, Option<KotlinAny>>) -> Inferred { put_resolved_value(field_name, value, arguments) }
