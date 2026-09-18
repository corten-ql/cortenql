// Draft only. Source core/engine/runtime/src/main/kotlin/viaduct/engine/runtime/execution/FieldCompleter.kt
use std::collections::{HashMap, HashSet};
use vd_shared_deferred::deferred_extensions::as_deferred;
use vd_engine_api::checker_result::CheckerResult;
use vd_engine_api::coordinate::gj;
use crate::cell::Cell;
use crate::field_resolution_result::FieldResolutionResult;
use crate::object_engine_result_impl::ObjectEngineResultImpl;
use crate::value::Value;
use crate::object_engine_result::ObjectEngineResult;
use crate::incremental_directive_validation::subscription_defer_error;
use vd_shared_utils::if_debug::if_debug;
use vd_shared_utils::logger_property::logger;

// Kotlin line 43
pub struct FieldCompleter {
    data_fetcher_exception_handler: DataFetcherExceptionHandler,
    airbnb_bypass_policy_check_during_completion: bool,
}

impl FieldCompleter {
    pub fn new(data_fetcher_exception_handler: DataFetcherExceptionHandler, airbnb_bypass_policy_check_during_completion: bool) -> Self {
        Self { data_fetcher_exception_handler, airbnb_bypass_policy_check_during_completion }
    }

    fn should_bypass_checker(&self, field: CollectedField, parameters: ExecutionParameters) -> bool { parameters.bypass_checks_during_completion || (self.airbnb_bypass_policy_check_during_completion && field.merged_field.single_field.has_directive(AIRBNB_BYPASS_POLICY_CHECK_DIRECTIVE)) }

    pub fn complete_object(&self, parameters: ExecutionParameters) -> Value<FieldCompletionResult> {
        let instrumentation_params = InstrumentationExecutionStrategyParameters::new(parameters.execution_context_with_local_context, parameters.gj_parameters);
        let ctx_complete_object = non_null_ctx(parameters.instrumentation.begin_complete_object(instrumentation_params, parameters.execution_context.instrumentation_state));
        let current_oer = parameters.current_object_engine_result;
        let collected = collect_fields(current_oer.type_, parameters);
        let wait_for_all_object_fields = should_wait_for_all_object_fields(parameters, collected);
        let barrier = Value::from_deferred(current_oer.lazy_resolution_state)::todo!("translate CallExpression at Kotlin line 129");
        return barrier.todo!("translate CallExpression at Kotlin line 137");
    }

    fn should_wait_for_all_object_fields(&self, parameters: ExecutionParameters, collected: Result) -> bool {
        if !parameters.engine_execution_context.incremental_execution_enabled { return true };
        if todo!("translate IsExpression at Kotlin line 191") { return false };
        if parameters.defer_usage_set.is_not_empty() || collected.new_defer_usages.is_not_empty() { return false };
        if parameters.constants.wait_for_fields_without_defer && !parameters.is_child_plan { return true };
        let object_type_name = parameters.current_object_engine_result.type_.name;
        return collected.collected_fields_map.values.todo!("translate CallExpression at Kotlin line 200");
    }

    pub fn execute_execution_plan(&self, ctx: ExecutionParameters, execution_plan: ExecutionPlan) -> Value<ExecutionPlanResult> {
        let completion = ctx.constants.field_completer.complete_execution_group_fields(ctx, execution_plan.collected_fields_map);
        if execution_plan.new_collected_fields_maps.is_empty() { return completion };
        return completion.todo!("translate CallExpression at Kotlin line 221");
    }

    pub fn complete_execution_group_fields(&self, ctx: ExecutionParameters, collected_fields_map: CollectedFieldsMap) -> Value<ExecutionPlanResult> {
        if !can_wait_for_group_fetches(ctx, collected_fields_map) { return complete_collected_fields(ctx, collected_fields_map) };
        let prepared_fields = prepare_group_fields(ctx, collected_fields_map);
        let early_completions = prepared_fields.todo!("translate CallExpression at Kotlin line 239");
        return Value::wait_all(early_completions)::todo!("translate CallExpression at Kotlin line 240");
    }

    fn can_wait_for_group_fetches(&self, ctx: ExecutionParameters, collected_fields_map: CollectedFieldsMap) -> bool {
        if collected_fields_map.len() < 2 { return false };
        let object_type_name = ctx.current_object_engine_result.type_.name;
        todo!("translate ForExpression at Kotlin line 260");
        return true;
    }

    fn prepare_group_fields(&self, ctx: ExecutionParameters, collected_fields_map: CollectedFieldsMap) -> Vec<PreparedGroupField> {
        let current_oer = ctx.current_object_engine_result;
        let object_type = current_oer.type_;
        return collected_fields_map.values.todo!("translate CallExpression at Kotlin line 280");
    }

    fn complete_prepared_group_fields(&self, ctx: ExecutionParameters, prepared_fields: Vec<PreparedGroupField>) -> Value<ExecutionPlanResult> {
        let field_values = prepared_fields.todo!("translate CallExpression at Kotlin line 298");
        return assemble_field_results(field_values);
    }

    pub fn complete_collected_fields(&self, ctx: ExecutionParameters, collected_fields_map: CollectedFieldsMap) -> Value<ExecutionPlanResult> {
        let field_values = collected_fields_map.todo!("translate CallExpression at Kotlin line 320");
        return assemble_field_results(field_values);
    }

    fn assemble_field_results(&self, field_values: Vec<(String, Value<FieldCompletionResult>)>) -> Value<ExecutionPlanResult> { Value::wait_all(field_values.todo!("translate CallExpression at Kotlin line 328"))::todo!("translate CallExpression at Kotlin line 328") }

    pub fn complete_field(&self, ctx: ExecutionParameters, field: CollectedField) -> Value<FieldCompletionResult> {
        let current_oer = ctx.current_object_engine_result;
        let field_parameters = ctx.for_field(current_oer.type_, field);
        let field_key = build_oer_key_for_field(field_parameters, field);
        return complete_field(ctx, field, field_parameters, field_key, current_oer.get_value(field_key, RAW_VALUE_SLOT));
    }

    fn complete_field(&self, ctx: ExecutionParameters, field: CollectedField, field_parameters: ExecutionParameters, field_key: Key, raw_slot_value: Value<KotlinAny>) -> Value<FieldCompletionResult> {
        let unhandled_field_value = combine_values(raw_slot_value, ctx.current_object_engine_result.get_value(field_key, ACCESS_CHECK_SLOT), should_bypass_checker(field, ctx), field.field_name, field_parameters.path);
        return complete_field(field, field_parameters, unhandled_field_value);
    }

    fn combine_values(&self, raw_slot_value: Value<KotlinAny>, checker_slot_value: Value<KotlinAny>, bypass_checker: bool, field_name: String, path: ResultPath) -> Value<FieldResolutionResult> {
        let field_resolution_result_value = todo!("translate CallExpression at Kotlin line 375");
        if bypass_checker {
            log.todo!("translate CallExpression at Kotlin line 380");
        };
        if bypass_checker || checker_slot_value == Value::null_value {
            return field_resolution_result_value;
        };
        let checker_result_value = todo!("translate CallExpression at Kotlin line 389");
        return field_resolution_result_value.todo!("translate CallExpression at Kotlin line 392");
    }

    fn handle_exception_with_capture(&self, params: ExecutionParameters, field: CollectedField) -> Value<(FieldResolutionResult, Option<KotlinError>)> {
        return self.todo!("translate CallExpression at Kotlin line 427");
    }

    fn handle_exception(&self, params: ExecutionParameters, field: CollectedField) -> Value<FieldResolutionResult> { handle_exception_with_capture(params, field).todo!("translate CallExpression at Kotlin line 444") }

    fn handle_fetching_exception(&self, data_fetching_environment_provider: Box<dyn Fn() -> DataFetchingEnvironment>, exception: KotlinError) -> Value<DataFetcherExceptionHandlerResult> {
        let dfe = data_fetching_environment_provider();
        let data_fetcher_exception_handler_parameters = DataFetcherExceptionHandlerParameters::new_exception_parameters()::data_fetching_environment(dfe)::exception(exception)::build();
        return todo!("translate TryExpression at Kotlin line 463");
    }

    pub fn complete_field(&self, field: CollectedField, parameters: ExecutionParameters, field_resolution_result: Value<FieldResolutionResult>) -> Value<FieldCompletionResult> {
        let execution_step_info = parameters.execution_step_info;
        let inst_params = InstrumentationFieldCompleteParameters::new(parameters.execution_context_with_local_context, parameters.gj_parameters, todo!("translate LambdaExpression at Kotlin line 495"), field_resolution_result);
        let field_complete_inst_ctx = todo!("translate TryExpression at Kotlin line 499");
        let handled_field_value = field_resolution_result.handle_exception_with_capture(parameters, field);
        return handled_field_value.todo!("translate CallExpression at Kotlin line 508");
    }

    fn complete_value(&self, field: CollectedField, parameters: ExecutionParameters, field_result_value: Value<FieldResolutionResult>, field_complete_inst_ctx: Option<InstrumentationContext<KotlinAny>>) -> Value<FieldCompletionResult> { field_result_value.todo!("translate CallExpression at Kotlin line 548") }

    fn complete_value_for_null(&self, parameters: ExecutionParameters) -> Value<FieldCompletionResult> { Value::from_value(FieldCompletionResult::null_value(parameters)) }

    fn get_field_completion_result_for_exception(&self, throwable: KotlinError) -> Value<FieldCompletionResult> { Value::from_throwable(throwable) }

    fn with_non_null_validation(&self, parameters: ExecutionParameters, result: Value<FieldCompletionResult>) -> Value<FieldCompletionResult> { result.todo!("translate CallExpression at Kotlin line 602") }

    fn complete_value_for_list(&self, field: CollectedField, parameters: ExecutionParameters, result: KotlinAny) -> Value<FieldCompletionResult> {
        let cells = todo!("translate CallExpression at Kotlin line 636");
        let bypass_check = should_bypass_checker(field, parameters);
        let list_values = cells.todo!("translate CallExpression at Kotlin line 640");
        let instrumentation_params = InstrumentationFieldCompleteParameters::new(parameters.execution_context_with_local_context, parameters.gj_parameters, todo!("translate LambdaExpression at Kotlin line 646"), list_values);
        let complete_list_ctx = non_null_ctx(parameters.instrumentation.begin_field_list_completion(instrumentation_params, parameters.execution_context.instrumentation_state));
        complete_list_ctx.on_dispatched();
        let completed_values = list_values.todo!("translate CallExpression at Kotlin line 657");
        return Value::wait_all(completed_values)::todo!("translate CallExpression at Kotlin line 668");
    }

    fn complete_value_for_scalar(&self, parameters: ExecutionParameters, scalar_type: GraphQLScalarType, result: KotlinAny) -> Value<FieldCompletionResult> {
        let serialized = todo!("translate TryExpression at Kotlin line 700");
        return Value::from_value(FieldCompletionResult::scalar(serialized, parameters));
    }

    fn complete_value_for_enum(&self, parameters: ExecutionParameters, enum_type: GraphQLEnumType, result: Option<KotlinAny>) -> Value<FieldCompletionResult> {
        let serialized = todo!("translate WhenExpression at Kotlin line 733");
        return Value::from_value(FieldCompletionResult::enum_(serialized, parameters));
    }

    fn complete_value_for_object(&self, field: CollectedField, parameters: ExecutionParameters, result: FieldResolutionResult) -> Value<FieldCompletionResult> {
        let traversal_parameters = todo!("translate WhenExpression at Kotlin line 802");
        return complete_object(traversal_parameters);
    }
}

pub struct FieldCompleter_Companion {
    log: Inferred,
    airbnb_bypass_policy_check_directive: String,
}

impl FieldCompleter_Companion {
    pub fn new() -> Self {
        Self { log: todo!("derive property at Kotlin line 90"), airbnb_bypass_policy_check_directive: "bypassPolicyCheck".to_owned() }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct FieldCompleter_PreparedGroupField {
    pub field: CollectedField,
    pub parameters: ExecutionParameters,
    pub key: Key,
    pub fetch_result: Value<KotlinAny>,
    pub early_completion: Option<Value<FieldCompletionResult>>,
}

impl FieldCompleter_PreparedGroupField {
    pub fn new(field: CollectedField, parameters: ExecutionParameters, key: Key, fetch_result: Value<KotlinAny>, early_completion: Option<Value<FieldCompletionResult>>) -> Self {
        Self { field, parameters, key, fetch_result, early_completion }
    }
}
