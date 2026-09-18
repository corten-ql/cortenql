// Draft only. Source core/engine/runtime/src/main/kotlin/viaduct/engine/runtime/execution/FieldResolver.kt
use std::collections::{HashMap, HashSet};
use vd_shared_deferred::deferred_extensions::FatalCompletionCancellationException;
use vd_shared_deferred::thread_local_coroutine_context_manager::RequestParentJobContextElement;
use vd_shared_deferred::thread_local_coroutine_context_manager::current_request_parent_job_or_null;
use vd_shared_deferred::thread_local_coroutine_context_manager::thread_local_owning_job_or_null;
use vd_engine_api::checker_result::CheckerResult;
use vd_engine_api::engine_object_data::EngineObjectData;
use vd_engine_api::node_engine_object_data::NodeEngineObjectData;
use vd_engine_api::parent_supplied_value::ParentSuppliedValue;
use vd_engine_api::required_selection_set::RequiredSelectionSet;
use vd_engine_api::resolution_policy::ResolutionPolicy;
use vd_engine_api::instrument_node_fetching_parameters::InstrumentNodeFetchingParameters;
use vd_engine_api::coroutine_interop::CoroutineInterop;
use vd_engine_api::shadow_field_execution::ShadowFieldExecutionComparison;
use vd_engine_api::shadow_field_execution::ShadowFieldExecutionResults;
use crate::cell::Cell;
use crate::engine_execution_context_impl::EngineExecutionContextImpl;
use crate::fetched_value_with_extensions::FetchedValueWithExtensions;
use crate::field_resolution_result::FieldResolutionResult;
use crate::has_resolver::HasResolver;
use crate::lazy_engine_object_data::LazyEngineObjectData;
use crate::mat_source::MatSource;
use crate::object_engine_result_impl::ObjectEngineResultImpl;
use crate::value::Value;
use crate::field_fetching_exception::FieldFetchingException;
use crate::object_engine_result_impl::fetch_field_result_for_resolver;
use crate::key_tree::KeyTree;
use crate::ledger_reader::LedgerReader;
use crate::resolver_output_context::ResolverOutputContext;
use crate::object_engine_result::ObjectEngineResult;
use vd_shared_graphql::graph_ql_oss_extensions::is_parent_field;
use vd_shared_utils::if_debug::if_debug;
use vd_shared_utils::logger_property::logger;

// Kotlin line 75
#[derive(Debug, Clone, PartialEq)]
pub struct ParentFieldValue {
    pub parameters: ExecutionParameters,
}

impl ParentFieldValue {
    pub fn new(parameters: ExecutionParameters) -> Self {
        Self { parameters }
    }
}

// Kotlin line 80
pub trait FieldResolver {
    fn access_check_runner(&self) -> AccessCheckRunner;
    fn coroutine_interop(&self) -> CoroutineInterop;
    fn type_resolver(&self) -> Inferred { ResolveType::new() }
    fn fetch_object(&self, object_type: GraphQLObjectType, parameters: ExecutionParameters, execution_mode: ExecutionMode) -> Value<()> { fetch_object_dispatch(object_type, parameters, execution_mode).deep }
    fn fetch_object_dispatch(&self, object_type: GraphQLObjectType, parameters: ExecutionParameters, execution_mode: ExecutionMode) -> Dispatch<()> {
        let ledger_reader = prepare_ledger_reader(parameters);
        if parameters.current_object_engine_result.mat_source == None {
            return flatten_dispatch(ledger_reader.todo!("translate CallExpression at Kotlin line 188"));
        };
        let dispatch_ready = CompletableDeferred::new();
        let consume_fields: Inferred = todo!("translate LambdaExpression at Kotlin line 192");
        let query_context = parameters.constants.root_coroutine_context;
        let query_job = query_context[Job];
        todo!("translate NamedFunction at Kotlin line 204");
        let query_work = todo!("translate WhenExpression at Kotlin line 207");
        query_work.todo!("translate CallExpression at Kotlin line 219");
        return flatten_dispatch(Value::from_deferred(dispatch_ready)).copy(Value::from_deferred(query_work)::todo!("translate CallExpression at Kotlin line 223"));
    }
    fn flatten_dispatch(&self, dispatch: Value<Dispatch<()>>) -> Dispatch<()> { Dispatch::new(dispatch.todo!("translate CallExpression at Kotlin line 229"), dispatch.todo!("translate CallExpression at Kotlin line 230"), dispatch.todo!("translate CallExpression at Kotlin line 231")) }
    fn is_active_request_scope(&self, parameters: ExecutionParameters) -> bool {
        let request_job = todo!("translate SafeQualifiedExpression at Kotlin line 235");
        return request_job != None && todo!("translate BinaryExpression at Kotlin line 236") && todo!("translate SafeQualifiedExpression at Kotlin line 236") == true;
    }
    fn fetch_object(&self, parameters: ExecutionParameters) -> Value<()> {
        let object_type = parameters.current_object_engine_result.type_;
        let execution_mode = if is_mutation_namespace(parameters, object_type) { ExecutionMode::serial } else { ExecutionMode::normal };
        return fetch_object(object_type, parameters, execution_mode);
    }
    fn fetch_object_internal(&self, object_type: GraphQLObjectType, parameters: ExecutionParameters, ledger_reader: Option<LedgerReader>, execution_mode: ExecutionMode) -> Dispatch<()> {
        let instrumentation_parameters = InstrumentationExecutionStrategyParameters::new(parameters.execution_context_with_local_context, parameters.gj_parameters);
        let resolve_object_ctx = non_null_ctx(parameters.instrumentation.begin_fetch_object(instrumentation_parameters, parameters.execution_context.instrumentation_state));
        resolve_object_ctx.on_dispatched();
        todo!("translate TryExpression at Kotlin line 262");
    }
    fn dispatch_fields_in_parallel(&self, object_type: GraphQLObjectType, parameters: ExecutionParameters, collected: Result, ledger_reader: Option<LedgerReader>) -> Dispatch<()> {
        let fields = collected.collected_fields_map;
        let results = fields.values.todo!("translate CallExpression at Kotlin line 300");
        let non_deferred = if parameters.engine_execution_context.incremental_execution_enabled && collected.requires_execution_plan(parameters.defer_usage_set) {
            let initial_fields = BuildExecutionPlan::new(fields, parameters.defer_usage_set)::collected_fields_map;
            fields.keys.zip(results).todo!("translate CallExpression at Kotlin line 306").todo!("translate CallExpression at Kotlin line 306");
        } else {
            results.todo!("translate CallExpression at Kotlin line 308");
        };
        return Dispatch::new(Value::wait_all(results.todo!("translate CallExpression at Kotlin line 311")), Value::wait_all(results.todo!("translate CallExpression at Kotlin line 312")), Value::wait_all(non_deferred));
    }
    fn dispatch_fields_serially(&self, object_type: GraphQLObjectType, parameters: ExecutionParameters, fields: Vec<CollectedField>, ledger_reader: Option<LedgerReader>) -> Dispatch<()> {
        let initial: Value<()> = Value::from_value(Unit);
        let dispatches = vec![];
        let serial = fields.todo!("translate CallExpression at Kotlin line 326");
        return Dispatch::new(serial.todo!("translate CallExpression at Kotlin line 336"), serial.todo!("translate CallExpression at Kotlin line 337"), serial);
    }
    fn resolve_field(&self, parameters: ExecutionParameters, field: CollectedField, ledger_reader: Option<LedgerReader>, resolve_nested_selections: bool) -> Dispatch<FieldResolutionResult> {
        if !parameters.engine_execution_context.field_rss_origin_filtering_kill_switch_enabled {
            let runtime_object_type = todo!("translate CallExpression at Kotlin line 362");
            field.child_plans.todo!("translate CallExpression at Kotlin line 365");
        };
        return execute_field(parameters, field, ledger_reader, resolve_nested_selections);
    }
    fn launch_field_child_plans(&self, parameters: ExecutionParameters, field: CollectedField) {
        let field_resolver_dispatcher = parameters.engine_execution_context.dispatcher_registry.get_field_resolver_dispatcher(parameters.current_object_engine_result.type_.name, field.field_name);
        let object_selection_set_id = todo!("translate SafeQualifiedExpression at Kotlin line 389");
        let query_selection_set_id = todo!("translate SafeQualifiedExpression at Kotlin line 390");
        let resolver_selection_set_ids = set_of_not_null(object_selection_set_id, query_selection_set_id);
        let is_shadow_root_field = parameters.is_shadow_field_execution && todo!("translate SafeQualifiedExpression at Kotlin line 396") == false;
        let field_coordinate = todo!("translate BinaryExpression at Kotlin line 400");
        field.child_plans.todo!("translate CallExpression at Kotlin line 401");
    }
    fn launch_query_plan(&self, parameters: ExecutionParameters, plan: QueryPlan, execution_condition_env: Option<DataFetchingEnvironment>, target: ChildQueryPlanTarget, seen_rss_ids: HashSet<Id>, force_execution: bool) {
        let required_selection_set_id = plan.required_selection_set_id;
        if required_selection_set_id != None && todo!("translate BinaryExpression at Kotlin line 477") {
            return;
        };
        if !force_execution && !plan.execution_condition.should_execute(execution_condition_env) {
            log.todo!("translate CallExpression at Kotlin line 482");
            return;
        };
        plan.child_plan_ids.todo!("translate CallExpression at Kotlin line 490");
        parameters.todo!("translate CallExpression at Kotlin line 506");
    }
    fn execute_field(&self, parameters: ExecutionParameters, field: CollectedField, ledger_reader: Option<LedgerReader>, resolve_nested_selections: bool) -> Dispatch<FieldResolutionResult> {
        let current_oer = parameters.current_object_engine_result;
        let execution_step_info_for_field = parameters.execution_step_info;
        let data_fetching_environment_provider = FpKit::todo!("translate CallExpression at Kotlin line 545");
        let oer_key = build_oer_key_for_field(parameters, field);
        let is_parent_field = execution_step_info_for_field.field_definition.is_parent_field();
        let instrumentation_parameters = todo!("translate CallExpression at Kotlin line 549");
        let field_instrumentation_ctx = if is_parent_field {
            None;
        } else {
            non_null_ctx(parameters.instrumentation.begin_field_execution(instrumentation_parameters, parameters.execution_context.instrumentation_state));
        };
        todo!("translate SafeQualifiedExpression at Kotlin line 564");
        let field_resolution_result_value: Value<FieldResolutionResult> = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 567");
        let nested = field_resolution_result_value.todo!("translate CallExpression at Kotlin line 587");
        let production_dispatch = Dispatch::new(field_resolution_result_value, nested.todo!("translate CallExpression at Kotlin line 606"), nested.todo!("translate CallExpression at Kotlin line 607"));
        if parameters.is_shadow_field_execution {
            return production_dispatch;
        };
        let shadow_comparison = request_shadow_field_execution(parameters, instrumentation_parameters);
        if shadow_comparison == None {
            return production_dispatch;
        };
        if is_mutation_or_subscription_field(parameters) {
            log.warn("Ignoring shadow field execution request for unsupported field {}.{}".to_owned(), parameters.execution_step_info.object_type.name, field.field_name);
            return production_dispatch;
        };
        launch_shadow_field_execution(parameters, field, production_dispatch, shadow_comparison);
        return production_dispatch;
    }
    fn request_shadow_field_execution(&self, parameters: ExecutionParameters, instrumentation_parameters: InstrumentationFieldParameters) -> Option<ShadowFieldExecutionComparison> { todo!("translate TryExpression at Kotlin line 641") }
    fn launch_shadow_field_execution(&self, parameters: ExecutionParameters, field: CollectedField, production_dispatch: Dispatch<FieldResolutionResult>, comparison: ShadowFieldExecutionComparison) {
        parameters.todo!("translate CallExpression at Kotlin line 664");
    }
    async fn execute_shadow_field(&self, parameters: ExecutionParameters, field: CollectedField) -> Outcome { todo!("translate CallExpression at Kotlin line 698") }
    fn validate_registered_field_resolver(&self, parameters: ExecutionParameters, field: CollectedField) {
        let object_type = check_not_null(parameters.execution_step_info.object_type);
        todo!("translate CallExpression at Kotlin line 721");
    }
    async fn capture_outcome(&self) -> Outcome {
        let field_resolution_result = todo!("translate CallExpression at Kotlin line 730");
        return ShadowFieldExecutionResults::Outcome::new(field_resolution_result.todo!("translate CallExpression at Kotlin line 732"), todo!("translate SafeQualifiedExpression at Kotlin line 733").or_empty().to_list());
    }
    async fn capture_field_execution_result<T>(&self, block: Box<dyn Fn() -> T>) -> Result<T> { todo!("translate TryExpression at Kotlin line 739") }
    fn failed_field_execution_outcome(&self, throwable: KotlinError) -> Outcome { ShadowFieldExecutionResults::Outcome::new(Result::failure(throwable), vec![]) }
    fn compare_shadow_field_execution_results(&self, parameters: ExecutionParameters, comparison: ShadowFieldExecutionComparison, results: ShadowFieldExecutionResults) {
        todo!("translate TryExpression at Kotlin line 760");
    }
    async fn resolve_shallow_field_result(&self, parameters: ExecutionParameters, field: CollectedField) -> FieldResolutionResult {
        let dispatch = resolve_field(parameters, field, None, false);
        dispatch.deep.await_();
        let oer_key = build_oer_key_for_field(parameters, field);
        let field_directives = FieldExecutionHelpers::engine_selection_set(parameters, parameters.current_object_engine_result.type_, parameters.selection_set, parameters.query_plan.fragments)::field_directives_of_selection(parameters.current_object_engine_result.type_.name, field.response_key);
        return parameters.current_object_engine_result.fetch_field_result_for_resolver(oer_key, field_directives);
    }
    fn fetch_parent_field(&self, field: CollectedField, parameters: ExecutionParameters, data_fetching_environment_provider: Supplier<DataFetchingEnvironment>) -> FieldFetchResult {
        if parameters.is_shadow_field_execution {
            let failure = IllegalStateException::new("@parent fields are not supported during shadow field execution".to_owned());
            return FieldFetchResult::new(Value::from_throwable(failure), Value::from_throwable(failure));
        };
        let field_checker_result = self.access_check_runner.field_check(parameters, data_fetching_environment_provider);
        let result = field_resolution_result_from_data_fetcher_result(field, parameters, parameters.execution_step_info.unwrapped_non_null_type, parent_field_value(parameters), data_fetching_environment_provider);
        return FieldFetchResult::new(result, field_checker_result);
    }
    fn build_field_resolution_result(&self, parameters: ExecutionParameters, field_type: GraphQLOutputType, fetched_value: FetchedValue, resolution_policy: ResolutionPolicy, data_fetching_environment_provider: Supplier<DataFetchingEnvironment>, member_indices: Vec<i32>) -> Value<FieldResolutionResult> {
        let field = todo!("translate CallExpression at Kotlin line 864");
        let data = fetched_value.fetched_value.unwrap_or_else(|| return sync_field_resolution_result(None, fetched_value, resolution_policy));
        todo!("translate DestructuringDeclaration at Kotlin line 868");
        if effective_data == None {
            return sync_field_resolution_result(None, fetched_value, effective_resolution_policy);
        };
        if GraphQLTypeUtil::is_non_null(field_type) {
            return build_field_resolution_result(parameters, GraphQLTypeUtil::unwrap_non_null_as(field_type), fetched_value, effective_resolution_policy, data_fetching_environment_provider, member_indices);
        };
        if todo!("translate IsExpression at Kotlin line 880") {
            return sync_field_resolution_result(effective_data.parameters.current_object_engine_result, fetched_value, effective_resolution_policy, effective_data);
        };
        if GraphQLTypeUtil::is_list(field_type) {
            let new_field_type = GraphQLTypeUtil::unwrap_one_as(field_type);
            let result_iterable = todo!("translate CallExpression at Kotlin line 892");
            return sync_field_resolution_result(result_iterable.todo!("translate CallExpression at Kotlin line 896"), fetched_value, effective_resolution_policy, effective_data);
        };
        if GraphQLTypeUtil::is_leaf(field_type) {
            return sync_field_resolution_result(effective_data, fetched_value, effective_resolution_policy, effective_data);
        };
        if GraphQLTypeUtil::is_interface_or_union(field_type) {
            let resolved_type = self.type_resolver.resolve_type(parameters.execution_context, field.merged_field, effective_data, parameters.execution_step_info, field_type, fetched_value.local_context);
            return build_field_resolution_result(parameters, resolved_type, fetched_value, effective_resolution_policy, data_fetching_environment_provider, member_indices);
        };
        if todo!("translate IsExpression at Kotlin line 946") {
            return mk_oer(parameters, field, field_type, effective_data, fetched_value, effective_resolution_policy, member_indices).todo!("translate CallExpression at Kotlin line 955");
        };
        todo!("map exception to Result at Kotlin line 964");
    }
    fn prepare_ledger_reader(&self, parameters: ExecutionParameters) -> Value<Option<LedgerReader>> {
        let oer = parameters.current_object_engine_result;
        if oer.mat_source == None {
            return Value::from_value(None);
        };
        let prepared = todo!("translate TryExpression at Kotlin line 983");
        if prepared != None && prepared.ledger.covers(prepared.requested_shape) {
            return Value::from_value(ledger_reader(prepared, parameters));
        };
        let deferred = CompletableDeferred::new();
        parameters.todo!("translate CallExpression at Kotlin line 995");
        return Value::from_deferred(deferred);
    }
    fn ledger_reader(&self, mat_parameters: MatParameters, parameters: ExecutionParameters) -> LedgerReader { LedgerReader::new(mat_parameters.ledger, mat_parameters.path, mat_parameters.requested_shape, parameters.engine_execution_context.materialized_field_value_reader, mat_parameters.root_node_id) }
    fn mk_field_mat_ledger_source(&self, parameters: ExecutionParameters, effective_data: EngineObjectData, resolution_policy: ResolutionPolicy, member_indices: Vec<i32>, supplied_fields: Box<dyn Fn(Inferred) -> Option<Inferred>>) -> MatSource {
        let oss_filter = FieldOutputSelectionSetFilter::new(if resolution_policy == ResolutionPolicy::parent_managed {
            HasResolver::never;
        } else {
            let from_registry = HasResolver::from_registry(parameters.engine_execution_context.dispatcher_registry);
            if supplied_fields == None { from_registry } else { todo!("translate CallExpression at Kotlin line 1044") };
        });
        let mat = FieldMatImpl::new(parameters, oss_filter, resolution_policy, todo!("translate LambdaExpression at Kotlin line 1051"));
        let ledger = MatLedgerImpl::new(mat, parameters.engine_execution_context.materialized_field_value_reader);
        ledger.initialize(mat.result_from_initial_fetch(effective_data));
        return MatSource::Ledger::new(ledger, oss_filter, resolution_policy, supplied_fields);
    }
    fn mk_oer(&self, parameters: ExecutionParameters, field: CollectedField, field_type: GraphQLObjectType, effective_data: KotlinAny, fetched_value: FetchedValue, resolution_policy: ResolutionPolicy, member_indices: Vec<i32>) -> Value<ObjectEngineResultImpl> {
        let node_reference = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 1076");
        return todo!("translate WhenExpression at Kotlin line 1077");
    }
    fn mk_field_mat_oer(&self, parameters: ExecutionParameters, field_type: GraphQLObjectType, effective_data: EngineObjectData, resolution_policy: ResolutionPolicy, member_indices: Vec<i32>, supplied_fields: Box<dyn Fn(Inferred) -> Option<Inferred>>) -> Value<ObjectEngineResultImpl> { todo!("translate TryExpression at Kotlin line 1132") }
    fn mk_node_mat_oer(&self, parameters: ExecutionParameters, field: CollectedField, field_type: GraphQLObjectType, reference: NodeEngineObjectData, lazy_reference: LazyEngineObjectData, fetched_value: FetchedValue, resolution_policy: ResolutionPolicy) -> Value<ObjectEngineResultImpl> {
        let output_selection_set_filter = NodeOutputSelectionSetFilter::new(HasResolver::from_registry(parameters.engine_execution_context.dispatcher_registry));
        let mat = NodeMatImpl::new(reference, output_selection_set_filter, todo!("translate LambdaExpression at Kotlin line 1169"), todo!("translate LambdaExpression at Kotlin line 1181"));
        let ledger = MatLedgerImpl::new(mat, parameters.engine_execution_context.materialized_field_value_reader);
        let mat_source = MatSource::Ledger::new(ledger, output_selection_set_filter, reference.id);
        let engine_result = ObjectEngineResultImpl::new_pending_for_type(field_type, mat_source);
        let deferred = CompletableDeferred::new();
        parameters.todo!("translate CallExpression at Kotlin line 1189");
        return Value::from_deferred(deferred);
    }
    async fn mat_field_object(&self, original_parameters: ExecutionParameters, original_field: CollectedField, key_tree: KeyTree, selection_parameters: ExecutionParameters, member_indices: Vec<i32>, expected_type: GraphQLObjectType) -> Materialized {
        let mat_plan = materialization_plan(selection_parameters, key_tree);
        let mat_field = FieldExecutionHelpers::with_materialization_selection_set(original_field, original_parameters, mat_plan.selection_set);
        let mat_parameters = original_parameters.for_field_materialization(mat_field, mat_plan, selection_parameters);
        let data_fetching_environment_provider = FpKit::todo!("translate CallExpression at Kotlin line 1249");
        let raw_field_fetch = fetch_raw_field_value(mat_field, mat_parameters, FieldFetchSource::registered_data_fetcher, data_fetching_environment_provider, None);
        complete_field_fetching(raw_field_fetch);
        raw_field_fetch.data_fetcher_result.todo!("translate CallExpression at Kotlin line 1265").await_();
        let fetched_value = raw_field_fetch.fetched_value.await_();
        let mat_source = FieldExecutionHelpers::to_materialized_object_data(mat_parameters, fetched_value.fetched_value, member_indices);
        if mat_source != None && mat_source.type_.name != expected_type.name {
            todo!("map exception to Result at Kotlin line 1282");
        };
        if mat_source == None { return FieldMatImpl::Materialized::new(None, todo!("translate LambdaExpression at Kotlin line 1287")) };
        let plan_parameters = selection_parameters.copy(mat_parameters.mat_batch_depth);
        return FieldMatImpl::Materialized::new(mat_source, prepare_mat_plan_launch(plan_parameters, mat_plan, key_tree));
    }
    fn prepare_mat_plan_launch(&self, selection_parameters: ExecutionParameters, mat_plan: QueryPlan, key_tree: KeyTree) -> Box<dyn Fn() -> ()> {
        if key_tree.is_empty() { return todo!("translate LambdaExpression at Kotlin line 1300") };
        check_not_null(todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 1302"));
        if !mat_plan.execution_condition.should_execute(None) { return todo!("translate LambdaExpression at Kotlin line 1303") };
        return todo!("translate LambdaExpression at Kotlin line 1305");
    }
    fn sync_field_resolution_result(&self, engine_result: Option<KotlinAny>, fetched_value: FetchedValue, resolution_policy: ResolutionPolicy, original_source: Option<KotlinAny>) -> Value<FieldResolutionResult> { Value::from_value(FieldResolutionResult::from_fetched_value(engine_result, fetched_value, resolution_policy, original_source)) }
    fn lazy_object_engine_result(&self, parameters: ExecutionParameters, field_type: GraphQLObjectType, lazy_data: LazyEngineObjectData) -> Value<ObjectEngineResultImpl> {
        let engine_result = ObjectEngineResultImpl::new_pending_for_type(field_type);
        parameters.todo!("translate CallExpression at Kotlin line 1337");
        return Value::from_value(engine_result);
    }
    async fn resolve_lazy_data(&self, parameters: ExecutionParameters, field_type: GraphQLObjectType, lazy_data: LazyEngineObjectData) -> Option<EngineObjectData> { todo!("translate CallExpression at Kotlin line 1359") }
    async fn resolve_with_node_fetching_instrumentation<T>(&self, parameters: ExecutionParameters, field_type: GraphQLObjectType, resolve: Box<dyn Fn() -> T>) -> T {
        let node_resolver_metadata = todo!("translate SafeQualifiedExpression at Kotlin line 1374");
        let node_instr_ctx = parameters.instrumentation.begin_node_fetching(InstrumentNodeFetchingParameters::new(parameters.query_plan.attribution, node_resolver_metadata), parameters.execution_context.instrumentation_state);
        todo!("translate SafeQualifiedExpression at Kotlin line 1383");
        return todo!("translate TryExpression at Kotlin line 1384");
    }
    fn maybe_fetch_nested_object(&self, field_resolution_result: FieldResolutionResult, output_type: GraphQLOutputType, field: CollectedField, parameters: ExecutionParameters) -> Dispatch<()> {
        if field_resolution_result.engine_result == None {
            let done = Value::from_value(Unit);
            return Dispatch::new(done, done);
        };
        return todo!("translate WhenExpression at Kotlin line 1420");
    }
    fn update_list_item_parameters(&self, parameters: ExecutionParameters, item_index: i32) -> ExecutionParameters {
        let indexed_path = parameters.path.segment(item_index);
        let exec_step_info_for_item = execution_step_info_factory.new_execution_step_info_for_list_element(parameters.execution_step_info, indexed_path);
        return parameters.copy(exec_step_info_for_item);
    }
    fn fetch_field(&self, field: CollectedField, parameters: ExecutionParameters, field_fetch_source: FieldFetchSource, data_fetching_environment_provider: Supplier<DataFetchingEnvironment>) -> FieldFetchResult { todo!("translate TryExpression at Kotlin line 1526") }
    fn fetch_raw_field_value(&self, field: CollectedField, parameters: ExecutionParameters, field_fetch_source: FieldFetchSource, data_fetching_environment_provider: Supplier<DataFetchingEnvironment>, gating_checker_result: Option<Value<Option<CheckerResult>>>) -> RawFieldFetch {
        let data_fetcher = field_fetch_source.as_data_fetcher(parameters, field);
        let field_data_fetcher = FieldExecutionHelpers::prepare_field_data_fetcher(parameters, data_fetching_environment_provider, data_fetcher);
        let field_fetching_inst_ctx = parameters.instrumentation.begin_field_fetching(field_data_fetcher.instrumentation_parameters, parameters.execution_context.instrumentation_state).unwrap_or_else(|| FieldFetchingInstrumentationContext::noop);
        field_fetching_inst_ctx.on_dispatched();
        let instrumented_data_fetcher = FieldExecutionHelpers::instrument_data_fetcher(parameters, field_data_fetcher);
        let execute_data_fetcher = todo!("translate LambdaExpression at Kotlin line 1620");
        let data_fetcher_result = todo!("translate SafeQualifiedExpression at Kotlin line 1629").unwrap_or_else(|| execute_data_fetcher());
        let fetched_value = data_fetcher_result.todo!("translate CallExpression at Kotlin line 1637").todo!("translate CallExpression at Kotlin line 1644");
        return RawFieldFetch::new(fetched_value, data_fetcher_result, field_fetching_inst_ctx);
    }
    fn complete_field_fetching(&self, raw_field_fetch: RawFieldFetch, checker_result: Option<Value<Option<CheckerResult>>>) {
        raw_field_fetch.data_fetcher_result.todo!("translate CallExpression at Kotlin line 1668");
    }
    fn field_fetch_source(&self, ledger_reader: Option<LedgerReader>, key: Key) -> FieldFetchSource {
        if ledger_reader == None || key.name.starts_with("__".to_owned()) {
            return FieldFetchSource::registered_data_fetcher;
        };
        if !ledger_reader.can_fetch(key) { return FieldFetchSource::registered_data_fetcher };
        return FieldFetchSource::Ledger::new(ledger_reader, key);
    }
    fn as_data_fetcher(&self, parameters: ExecutionParameters, field: CollectedField) -> DataFetcher<KotlinAny> { todo!("translate WhenExpression at Kotlin line 1701") }
    fn ledger_field_value(&self, read: ReadResult, environment: DataFetchingEnvironment, parameters: ExecutionParameters, key: Key) -> Option<KotlinAny> { if !read.field_is_missing {
        read.value;
    } else {
        report_missing_ledger_field(environment, parameters.execution_step_info.object_type.name, key.name).unwrap_or_else(|| read.value);
    } }
    fn report_missing_ledger_field(&self, environment: DataFetchingEnvironment, object_type: String, field_name: String) -> Option<DataFetcherResult<Option<KotlinAny>>> {
        let output_context = environment.get_local_context_for_type().unwrap_or_else(|| return None);
        return ResolverOutputMissingFieldHandler::report_missing_field(environment, object_type, field_name, output_context);
    }
    fn field_resolution_result_from_data_fetcher_result(&self, field: CollectedField, parameters: ExecutionParameters, field_type: GraphQLOutputType, data_fetcher_result: Value<Option<KotlinAny>>, data_fetching_environment_provider: Supplier<DataFetchingEnvironment>) -> Value<FieldResolutionResult> {
        let raw_value = data_fetcher_result.todo!("translate CallExpression at Kotlin line 1756");
        return field_resolution_result_from_fetched_value(field, parameters, field_type, raw_value, data_fetching_environment_provider);
    }
    fn field_resolution_result_from_fetched_value(&self, field: CollectedField, parameters: ExecutionParameters, field_type: GraphQLOutputType, fetched_value: Value<FetchedValueWithExtensions>, data_fetching_environment_provider: Supplier<DataFetchingEnvironment>) -> Value<FieldResolutionResult> { fetched_value.todo!("translate CallExpression at Kotlin line 1776").todo!("translate CallExpression at Kotlin line 1778") }
    fn parent_field_value(&self, parameters: ExecutionParameters) -> Value<Option<KotlinAny>> {
        let ancestor = parameters.nearest_object_ancestor().unwrap_or_else(|| return Value::from_value(None));
        return Value::from_value(DataFetcherResult::new_result()::data(ParentFieldValue::new(ancestor))::local_context(ancestor.local_context)::build());
    }
    fn is_mutation_or_subscription_field(&self, parameters: ExecutionParameters) -> bool {
        let parent_type = parameters.execution_step_info.object_type;
        return todo!("translate WhenExpression at Kotlin line 1804");
    }
    fn should_execute_checker_sequentially(&self, parameters: ExecutionParameters) -> bool { is_mutation_or_subscription_field(parameters) }
    fn is_mutation_namespace(&self, parameters: ExecutionParameters, object_type: GraphQLObjectType) -> bool { parameters.engine_execution_context.full_schema.is_mutation_namespace_type(object_type.name) }
}

pub struct FieldResolver_Companion {
    log: Inferred,
}

impl FieldResolver_Companion {
    pub fn new() -> Self {
        Self { log: todo!("derive property at Kotlin line 113") }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct FieldResolver_FieldFetchResult {
    pub result: Value<FieldResolutionResult>,
    pub checker_result: Value<Option<CheckerResult>>,
}

impl FieldResolver_FieldFetchResult {
    pub fn new(result: Value<FieldResolutionResult>, checker_result: Value<Option<CheckerResult>>) -> Self {
        Self { result, checker_result }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct FieldResolver_RawFieldFetch {
    pub fetched_value: Value<FetchedValueWithExtensions>,
    pub data_fetcher_result: Value<Option<KotlinAny>>,
    pub instrumentation_context: FieldFetchingInstrumentationContext,
}

impl FieldResolver_RawFieldFetch {
    pub fn new(fetched_value: Value<FetchedValueWithExtensions>, data_fetcher_result: Value<Option<KotlinAny>>, instrumentation_context: FieldFetchingInstrumentationContext) -> Self {
        Self { fetched_value, data_fetcher_result, instrumentation_context }
    }
}

pub trait FieldResolver_FieldFetchSource {

}

#[derive(Debug, Clone, PartialEq)]
pub struct FieldResolver_FieldFetchSource_RegisteredDataFetcher {

}

impl FieldResolver_FieldFetchSource_RegisteredDataFetcher {
    pub fn new() -> Self {
        Self {  }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct FieldResolver_FieldFetchSource_Ledger {
    pub reader: LedgerReader,
    pub key: Key,
}

impl FieldResolver_FieldFetchSource_Ledger {
    pub fn new(reader: LedgerReader, key: Key) -> Self {
        Self { reader, key }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct FieldResolver_Dispatch<T> {
    pub shallow: Value<T>,
    pub deep: Value<()>,
    pub non_deferred: Value<()>,
}

impl<T> FieldResolver_Dispatch<T> {
    pub fn new(shallow: Value<T>, deep: Value<()>, non_deferred: Value<()>) -> Self {
        Self { shallow, deep, non_deferred }
    }
}
