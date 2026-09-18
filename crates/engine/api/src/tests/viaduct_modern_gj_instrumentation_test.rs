// Draft only. Source core/engine/api/src/test/kotlin/viaduct/engine/api/instrumentation/ViaductModernGJInstrumentationTest.kt
use std::collections::{HashMap, HashSet};
use crate::checker_executor::CheckerExecutor;

// Kotlin line 34
pub struct ViaductModernGJInstrumentationTest {

}

impl ViaductModernGJInstrumentationTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn standard_instrumentation_lifecycle_hooks_are_delegated(&self) {
        let delegate = mockk();
        let instrumentation = ViaductModernGJInstrumentation::from_standard_instrumentation(delegate);
        let create_state_parameters = mockk();
        let execution_parameters = mockk();
        let validation_parameters = mockk();
        let strategy_parameters = mockk();
        let operation_parameters = mockk();
        let state = mockk();
        let async_state = mockk();
        let async_state_future = CompletableFuture::completed_future(async_state);
        let parse_context = mockk();
        let validation_context = mockk();
        let strategy_context = mockk();
        let execution_context = mockk();
        let operation_context = mockk();
        todo!("translate BinaryExpression at Kotlin line 53");
        todo!("translate BinaryExpression at Kotlin line 54");
        todo!("translate BinaryExpression at Kotlin line 55");
        todo!("translate BinaryExpression at Kotlin line 56");
        todo!("translate BinaryExpression at Kotlin line 57");
        todo!("translate BinaryExpression at Kotlin line 58");
        todo!("translate BinaryExpression at Kotlin line 59");
        assert_same(state, instrumentation.create_state(create_state_parameters));
        assert_same(async_state_future, instrumentation.create_state_async(create_state_parameters));
        assert_same(parse_context, instrumentation.begin_parse(execution_parameters, state));
        assert_same(validation_context, instrumentation.begin_validation(validation_parameters, state));
        assert_same(strategy_context, instrumentation.begin_execution_strategy(strategy_parameters, state));
        assert_same(execution_context, instrumentation.begin_execution(execution_parameters, state));
        assert_same(operation_context, instrumentation.begin_execute_operation(operation_parameters, state));
        todo!("translate CallExpression at Kotlin line 69");
    }

    pub fn standard_instrumentation_field_hooks_are_delegated(&self) {
        let delegate = mockk();
        let instrumentation = ViaductModernGJInstrumentation::from_standard_instrumentation(delegate);
        let state = mockk();
        let field_parameters = mockk();
        let fetch_parameters = mockk();
        let completion_parameters = mockk();
        let execution_context = mockk();
        let fetching_context = mockk();
        let completion_context = mockk();
        let list_completion_context = mockk();
        todo!("translate BinaryExpression at Kotlin line 93");
        todo!("translate BinaryExpression at Kotlin line 94");
        todo!("translate BinaryExpression at Kotlin line 95");
        todo!("translate BinaryExpression at Kotlin line 96");
        assert_same(execution_context, instrumentation.begin_field_execution(field_parameters, state));
        assert_same(fetching_context, instrumentation.begin_field_fetching(fetch_parameters, state));
        assert_same(completion_context, instrumentation.begin_field_completion(completion_parameters, state));
        assert_same(list_completion_context, instrumentation.begin_field_list_completion(completion_parameters, state));
        todo!("translate CallExpression at Kotlin line 103");
    }

    pub fn standard_instrumentation_transformations_are_delegated(&self) {
        let delegate = mockk();
        let instrumentation = ViaductModernGJInstrumentation::from_standard_instrumentation(delegate);
        let state = mockk();
        let execution_parameters = mockk();
        let fetch_parameters = mockk();
        let document_and_variables = mockk();
        let transformed_document_and_variables = mockk();
        let data_fetcher = mockk();
        let transformed_data_fetcher = mockk();
        let execution_context = mockk();
        let transformed_execution_context = mockk();
        let execution_input = mockk();
        let transformed_execution_input = mockk();
        let execution_result = mockk();
        let transformed_execution_result = mockk();
        let transformed_execution_result_future = CompletableFuture::completed_future(transformed_execution_result);
        let schema = mockk();
        let transformed_schema = mockk();
        todo!("translate BinaryExpression at Kotlin line 132");
        todo!("translate BinaryExpression at Kotlin line 135");
        todo!("translate BinaryExpression at Kotlin line 136");
        todo!("translate BinaryExpression at Kotlin line 139");
        todo!("translate BinaryExpression at Kotlin line 142");
        todo!("translate BinaryExpression at Kotlin line 145");
        assert_same(transformed_document_and_variables, instrumentation.instrument_document_and_variables(document_and_variables, execution_parameters, state));
        assert_same(transformed_data_fetcher, instrumentation.instrument_data_fetcher(data_fetcher, fetch_parameters, state));
        assert_same(transformed_execution_context, instrumentation.instrument_execution_context(execution_context, execution_parameters, state));
        assert_same(transformed_execution_input, instrumentation.instrument_execution_input(execution_input, execution_parameters, state));
        assert_same(transformed_execution_result_future, instrumentation.instrument_execution_result(execution_result, execution_parameters, state));
        assert_same(transformed_schema, instrumentation.instrument_schema(schema, execution_parameters, state));
        todo!("translate CallExpression at Kotlin line 169");
    }

    pub fn viaduct_hooks_use_safe_defaults(&self) {
        let instrumentation = ViaductModernGJInstrumentation::from_standard_instrumentation(mockk(true));
        let strategy_parameters = mockk();
        let state = mockk();
        let checker_executor = mockk();
        let data_fetching_environment = mockk();
        let node_fetching_parameters = InstrumentNodeFetchingParameters::new(None, None);
        assert_not_null(instrumentation.begin_fetch_object(strategy_parameters, state));
        assert_not_null(instrumentation.begin_complete_object(strategy_parameters, state));
        assert_same(checker_executor, instrumentation.instrument_access_check(checker_executor, data_fetching_environment, strategy_parameters, state));
        assert_not_null(instrumentation.begin_node_fetching(node_fetching_parameters, state));
    }
}
