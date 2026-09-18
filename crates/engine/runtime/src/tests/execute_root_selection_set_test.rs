// Draft only. Source core/engine/runtime/src/test/kotlin/viaduct/engine/runtime/execution/ExecuteRootSelectionSetTest.kt
use std::collections::{HashMap, HashSet};
use vd_shared_arbitrary::util_63014771::as_schema;
use vd_engine_api::engine_schema::EngineSchema;
use vd_engine_api::incremental_execution_result::IncrementalEntry;
use vd_engine_api::incremental_execution_result::IncrementalExecutionResult;
use vd_engine_api::viaduct_modern_gj_instrumentation::ViaductModernGJInstrumentation;
use crate::tests::context_mocks::ContextMocks;

// Kotlin line 34
pub struct ExecuteRootSelectionSetTest {
    schema: Inferred,
    parameters: Inferred,
    ordinary_parameters: Inferred,
}

impl ExecuteRootSelectionSetTest {
    pub fn new() -> Self {
        Self { schema: EngineSchema::new("type Query { value: Int }".to_owned().as_schema), parameters: mk_execution_parameters().todo!("translate CallExpression at Kotlin line 36"), ordinary_parameters: self.parameters.copy(ContextMocks::new(self.parameters.engine_execution_context.full_schema, false)::engine_execution_context) }
    }

    pub fn object_completion_preserves_data_and_field_errors(&self) {
        let data = map_of(todo!("translate BinaryExpression at Kotlin line 53"));
        let errors = vec![error("field failed".to_owned())];
        let result = ViaductExecutionStrategy::build_execution_result(Result::success(FieldCompletionResult::ObjectResult::new(data, false)), errors);
        assert_eq!(data, result.get_data());
        assert_eq!(errors, result.errors);
        assert!(result.is_data_present);
    }

    pub fn without_deferred_work_both_execution_modes_return_a_complete_response(&self) { todo!("translate CallExpression at Kotlin line 68") }

    pub fn disabled_incremental_execution_rejects_deferred_groups_or_tasks(&self) { todo!("translate CallExpression at Kotlin line 84") }

    pub fn groups_without_tasks_still_produce_a_synchronous_result(&self) { todo!("translate CallExpression at Kotlin line 105") }

    pub fn root_completion_yields_pending_work_and_keeps_initial_and_deferred_errors_separate(&self) { todo!("translate CallExpression at Kotlin line 118") }

    pub fn root_instrumentation_rejects_invalid_group_results_before_scheduling_work(&self) -> Vec<DynamicTest> { vec![Triple::new("absent data".to_owned(), ExecutionResult::new_execution_result()::add_error(error("failure".to_owned()))::build(), "Execution group results must contain data".to_owned()), Triple::new("scalar data".to_owned(), ExecutionResult::new_execution_result()::data(1)::build(), "Execution group data must be a map with string keys or null".to_owned()), Triple::new("non-string key".to_owned(), ExecutionResult::new_execution_result()::data(map_of(todo!("translate BinaryExpression at Kotlin line 162")))::build(), "Execution group data must be a map with string keys or null".to_owned()), Triple::new("null without errors".to_owned(), ExecutionResult::new_execution_result()::data(None)::build(), "Failed execution groups must contain errors".to_owned())].todo!("translate CallExpression at Kotlin line 164") }

    pub fn root_instrumentation_removing_a_completed_object_discards_its_deferred_work(&self) { todo!("translate CallExpression at Kotlin line 183") }

    pub fn stopping_incremental_delivery_cancels_outstanding_tasks(&self) { todo!("translate CallExpression at Kotlin line 201") }

    pub fn object_and_list_results_carry_work_from_child_values(&self) { todo!("translate CallExpression at Kotlin line 234") }

    pub fn null_or_failed_root_completion_produces_a_synchronous_result_with_errors(&self) { todo!("translate CallExpression at Kotlin line 262") }

    pub fn non_null_failure_reaching_the_root_produces_present_null_data(&self) {
        let root = ExecutionStepInfo::new_execution_step_info()::type_(self.schema.schema.query_type)::path(ResultPath::root_path())::build();
        let field = self.schema.schema.query_type.get_field_definition("value".to_owned());
        let step = ExecutionStepInfo::new_execution_step_info()::type_(GraphQLNonNull::non_null(field.type_))::field_definition(field)::parent_info(root)::path(root.path.segment("value".to_owned()))::build();
        let exception = NonNullableFieldWasNullException::new(step, step.path);
        let errors = vec![NonNullableFieldWasNullError::new(exception)];
        let result = ViaductExecutionStrategy::build_execution_result(Result::failure(exception), errors);
        assert!(result.is_data_present);
        assert_null(result.get_data());
        assert_eq!(errors, result.errors);
    }

    fn with_group_instrumentation(&self, transform: Box<dyn Fn(ExecutionResult) -> ExecutionResult>) -> ExecutionParameters {
        let instrumentation = todo!("translate ObjectLiteralExpression at Kotlin line 300");
        return self.parameters.copy(self.parameters.constants.copy(self.parameters.execution_context.todo!("translate CallExpression at Kotlin line 310")));
    }

    fn error(&self, message: String) -> GraphQLError { GraphQLError::new_error()::message(message)::build() }
}
