// Draft only. Source core/engine/runtime/src/test/kotlin/viaduct/engine/runtime/execution/ExecuteExecutionPlanTest.kt
use std::collections::{HashMap, HashSet};
use crate::field_resolution_result::FieldResolutionResult;
use crate::object_engine_result_impl::ObjectEngineResultImpl;
use crate::value::Value;
use crate::composite_local_context::CompositeLocalContext;
use vd_engine_api::viaduct_data_fetching_environment::engine_execution_context;
use crate::tests::context_mocks::ContextMocks;

// Kotlin line 27
pub struct ExecuteExecutionPlanTest {
    completer: Inferred,
}

impl ExecuteExecutionPlanTest {
    pub fn new() -> Self {
        Self { completer: FieldCompleter::new(SimpleDataFetcherExceptionHandler::new(), false) }
    }

    pub fn object_completion_applies_enclosing_field_nullability(&self, object_type: String, incremental_execution_enabled: bool) { todo!("translate CallExpression at Kotlin line 36") }

    pub fn object_completion_registers_newly_collected_defers_at_the_response_path(&self) { todo!("translate CallExpression at Kotlin line 71") }

    pub fn object_completion_links_new_groups_to_inherited_parents(&self) { todo!("translate CallExpression at Kotlin line 90") }

    pub fn object_completion_preserves_the_defer_map_when_incremental_execution_is_disabled(&self) { todo!("translate CallExpression at Kotlin line 110") }

    pub fn execution_plans_without_deferred_fields_complete_synchronously_including_empty_plans(&self) { todo!("translate CallExpression at Kotlin line 134") }

    pub fn object_completion_returns_current_fields_without_waiting_for_deferred_groups(&self) { todo!("translate CallExpression at Kotlin line 154") }

    pub fn a_deferred_non_null_failure_stays_separate_from_the_initial_result(&self) { todo!("translate CallExpression at Kotlin line 192") }

    pub fn object_completion_waits_for_lazy_object_validity_before_returning_fields_or_work(&self) { todo!("translate CallExpression at Kotlin line 215") }

    pub fn lazy_objects_resolved_to_null_discard_fields_and_deferred_work(&self) { todo!("translate CallExpression at Kotlin line 238") }

    pub fn plans_preserve_nested_work_and_complete_object_fields_in_their_enclosing_defer_context(&self) { todo!("translate CallExpression at Kotlin line 262") }

    async fn complete_with_field_failure(&self, ctx: ExecutionParameters, response_key: String) -> DeferMap {
        let fields = FieldExecutionHelpers::collect_fields(ctx.current_object_engine_result.type_, ctx)::collected_fields_map;
        set_raw_field_value(ctx, fields.get_value(response_key), Value::from_throwable(IllegalStateException::new("failed".to_owned())));
        ctx.current_object_engine_result.field_resolution_state.complete(Unit);
        let mut defer_map: DeferMap;
        let handler = todo!("translate CallExpression at Kotlin line 474");
        let field_completer = FieldCompleter::new(handler, false);
        let completion_ctx = ctx.copy(ctx.constants.copy(field_completer));
        let result = field_completer.complete_object(completion_ctx).await_();
        if result.work.tasks.is_empty() {
            assert_eq!(map_of(todo!("translate BinaryExpression at Kotlin line 485")), result.value);
        } else {
            assert_eq!(HashMap::new(), result.value);
            assert_eq!(map_of(todo!("translate BinaryExpression at Kotlin line 488")), result.work.tasks.single().run().data);
        };
        return defer_map;
    }

    fn execute_plan(&self, ctx: ExecutionParameters, plan: ExecutionPlan) -> Value<ExecutionPlanResult> {
        let collected = FieldExecutionHelpers::collect_fields(ctx.current_object_engine_result.type_, ctx);
        let completion_ctx = ctx.with_new_defer_map(GetNewDeferMap::new(collected.new_defer_usages, ctx.path, ctx.defer_map));
        return self.completer.execute_execution_plan(completion_ctx, plan);
    }

    fn resolved(&self, value: Option<KotlinAny>) -> Inferred { FieldResolutionResult::new(value, vec![], CompositeLocalContext::empty, HashMap::new(), value) }
}

pub struct ExecuteExecutionPlanTest_GraphQLJsTests {

}

impl ExecuteExecutionPlanTest_GraphQLJsTests {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn can_defer_fragments_containing_scalar_types(&self) { todo!("translate CallExpression at Kotlin line 305") }

    pub fn does_not_emit_empty_defer_fragments(&self) { todo!("translate CallExpression at Kotlin line 333") }

    pub fn emits_children_of_empty_defer_fragments(&self) { todo!("translate CallExpression at Kotlin line 350") }

    pub fn can_separately_emit_defer_fragments_with_different_labels_with_varying_fields(&self) { todo!("translate CallExpression at Kotlin line 372") }

    pub fn handles_errors_thrown_in_deferred_fragments(&self) { todo!("translate CallExpression at Kotlin line 407") }

    pub fn handles_non_nullable_errors_thrown_outside_deferred_fragments(&self) { todo!("translate CallExpression at Kotlin line 438") }
}
