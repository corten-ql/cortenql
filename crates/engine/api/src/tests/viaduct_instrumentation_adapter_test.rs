// Draft only. Source core/engine/api/src/test/kotlin/viaduct/engine/api/instrumentation/ViaductInstrumentationAdapterTest.kt
use std::collections::{HashMap, HashSet};
use crate::checker_executor::CheckerExecutor;
use crate::shadow_field_execution::ShadowFieldExecutionComparison;

// Kotlin line 31
pub struct ViaductInstrumentationAdapterTest {
    standard_instrumentation_base: ViaductInstrumentationBase,
}

impl ViaductInstrumentationAdapterTest {
    pub fn new() -> Self {
        Self { standard_instrumentation_base: todo!("derive property at Kotlin line 152") }
    }

    pub fn the_adapter_returns_an_incremental_observer_only_when_the_wrapped_instrumentation_supplies_one(&self) {
        let parameters = mockk();
        let state = todo!("translate ObjectLiteralExpression at Kotlin line 35");
        let context = todo!("translate ObjectLiteralExpression at Kotlin line 36");
        let instrumentation = todo!("translate CallExpression at Kotlin line 37");
        assert_same(context, ViaductInstrumentationAdapter::new(instrumentation)::begin_incremental_execution(parameters, state));
        assert_null(ViaductInstrumentationBase::new()::as_standard_instrumentation()::begin_incremental_execution(parameters, state));
        assert_null(ViaductModernGJInstrumentation::from_standard_instrumentation(mockk())::begin_incremental_execution(parameters, state));
    }

    pub fn set_up(&self) {
        self.standard_instrumentation_base = mockk(true);
        todo!("translate BinaryExpression at Kotlin line 157");
    }

    pub fn test_standard_instrumentation_adapter(&self) {
        let instrumentation = self.standard_instrumentation_base.as_standard_instrumentation;
        assert_null(instrumentation.create_state(mockk()));
        instrumentation.begin_execution(mockk(), mockk());
        todo!("translate CallExpression at Kotlin line 167");
        instrumentation.begin_parse(mockk(), mockk());
        todo!("translate CallExpression at Kotlin line 170");
        instrumentation.begin_validation(mockk(), mockk());
        todo!("translate CallExpression at Kotlin line 173");
        instrumentation.begin_execute_operation(mockk(), mockk());
        todo!("translate CallExpression at Kotlin line 176");
        instrumentation.begin_execution_strategy(mockk(), mockk());
        todo!("translate CallExpression at Kotlin line 179");
        instrumentation.begin_subscribed_field_event(mockk(), mockk());
        todo!("translate CallExpression at Kotlin line 182");
        instrumentation.instrument_execution_input(mockk(), mockk(), mockk());
        todo!("translate CallExpression at Kotlin line 185");
        instrumentation.instrument_document_and_variables(mockk(), mockk(), mockk());
        todo!("translate CallExpression at Kotlin line 188");
        instrumentation.instrument_schema(mockk(), mockk(), mockk());
        todo!("translate CallExpression at Kotlin line 191");
        instrumentation.instrument_execution_context(mockk(), mockk(), mockk());
        todo!("translate CallExpression at Kotlin line 194");
        instrumentation.instrument_execution_result(mockk(), mockk(), mockk());
        todo!("translate CallExpression at Kotlin line 197");
    }

    pub fn begin_execution_strategy_uses_the_base_instrumentation_default(&self) {
        let instrumentation = ViaductInstrumentationBase::new()::as_standard_instrumentation;
        assert_not_null(instrumentation.begin_execution_strategy(mockk(), None));
    }

    pub fn delagation_is_called(&self) {
        let instrumentation_base = TestModernInstrumentation::new();
        let instrumentation = instrumentation_base.as_standard_instrumentation;
        todo!("translate AnnotatedExpression at Kotlin line 213");
        let parameters = mockk();
        instrumentation.begin_fetch_object(parameters, None);
        assert(instrumentation_base.begin_fetch_object_called);
        instrumentation.begin_complete_object(parameters, None);
        assert(instrumentation_base.begin_complete_object_called);
        instrumentation.instrument_data_fetcher(mockk(), mockk(), None);
        assert(instrumentation_base.instrument_data_fetcher_called);
        instrumentation.begin_field_fetch(mockk(), mockk());
        assert(instrumentation_base.begin_field_fetch_called);
        instrumentation.begin_field_execution(mockk(), mockk());
        assert(instrumentation_base.begin_field_execution_called);
        instrumentation.request_shadow_field_execution(mockk(), mockk());
        assert(instrumentation_base.shadow_field_execution_called);
        instrumentation.begin_field_completion(mockk(), mockk());
        assert(instrumentation_base.begin_field_completion_called);
        instrumentation.begin_field_list_completion(mockk(), mockk());
        assert(instrumentation_base.begin_field_list_completion_called);
        instrumentation.instrument_access_check(mockk(), mockk(), mockk(), mockk());
        assert(instrumentation_base.instrument_access_check_called);
        let node_fetching_params = InstrumentNodeFetchingParameters::new(None, None);
        instrumentation.begin_node_fetching(node_fetching_params, None);
        assert(instrumentation_base.begin_node_fetching_called);
    }

    pub fn field_fetching_preserves_modern_context_identity_including_null(&self) {
        let expected_parameters = mockk();
        let expected_state = mockk();
        todo!("translate ForExpression at Kotlin line 256");
    }

    pub fn field_fetching_opt_in_supports_operation_defaults_without_a_base_class(&self) {
        let delegate = todo!("translate ObjectLiteralExpression at Kotlin line 278");
        let adapter = ViaductInstrumentationAdapter::new(delegate);
        let input = ExecutionInput::new_execution_input()::query("{ __typename }".to_owned())::build();
        let execution_context = mockk();
        let result = mockk();
        assert_null(todo!("translate PostfixExpression at Kotlin line 289").join());
        assert_same(input, adapter.instrument_execution_input(input, mockk(), None));
        assert_same(execution_context, adapter.instrument_execution_context(execution_context, mockk(), None));
        assert_same(result, adapter.instrument_execution_result(result, mockk(), None).join());
        assert_same(FieldFetchingInstrumentationContext::noop, adapter.begin_field_fetching(mockk(), None));
    }

    pub fn field_fetching_adapts_legacy_callbacks_exactly_once(&self) {
        let expected_parameters = mockk();
        let expected_state = mockk();
        let legacy_context = mockk(true);
        let mut calls = 0;
        let delegate = todo!("translate ObjectLiteralExpression at Kotlin line 302");
        let result = Any::new();
        let error = IllegalStateException::new("field failed".to_owned());
        let context = todo!("translate PostfixExpression at Kotlin line 316");
        context.on_dispatched();
        context.on_fetched_value(result);
        context.on_completed(result, error);
        assert_eq!(1, calls);
        todo!("translate CallExpression at Kotlin line 322");
    }

    pub fn field_fetching_provides_a_no_op_context_for_nonparticipants(&self) {
        let context = todo!("translate PostfixExpression at Kotlin line 330");
        assert_same(FieldFetchingInstrumentationContext::noop, context);
        context.on_dispatched();
        context.on_fetched_value(Any::new());
        context.on_completed(None, IllegalStateException::new("field failed".to_owned()));
    }

    pub fn transform_result_transforms_synchronous_data_fetcher_results(&self) {
        let instrumentation = TestModernInstrumentation::new();
        let transformed_data_fetcher = instrumentation.todo!("translate CallExpression at Kotlin line 341");
        assert_eq!("value transformed".to_owned(), transformed_data_fetcher.get(mockk()));
    }

    pub fn as_standard_instrumentation_method_returns_adapter(&self) {
        let base = TestModernInstrumentation::new();
        let adapter = base.as_standard_instrumentation();
        assert!(todo!("translate IsExpression at Kotlin line 353"));
    }

    pub fn begin_node_fetching_returns_no_op_when_with_begin_node_fetching_is_not_implemented(&self) {
        let instrumentation = self.standard_instrumentation_base.as_standard_instrumentation;
        let node_fetching_params = InstrumentNodeFetchingParameters::new(None, None);
        let result = instrumentation.begin_node_fetching(node_fetching_params, None);
        assert_not_null(result);
    }
}

pub struct ViaductInstrumentationAdapterTest_TestModernInstrumentation {
    pub begin_fetch_object_called: bool,
    pub begin_complete_object_called: bool,
    pub instrument_data_fetcher_called: bool,
    pub begin_field_fetch_called: bool,
    pub begin_field_execution_called: bool,
    pub shadow_field_execution_called: bool,
    pub begin_field_completion_called: bool,
    pub begin_field_list_completion_called: bool,
    pub instrument_access_check_called: bool,
    pub begin_node_fetching_called: bool,
}

impl ViaductInstrumentationAdapterTest_TestModernInstrumentation {
    pub fn new() -> Self {
        Self { begin_fetch_object_called: false, begin_complete_object_called: false, instrument_data_fetcher_called: false, begin_field_fetch_called: false, begin_field_execution_called: false, shadow_field_execution_called: false, begin_field_completion_called: false, begin_field_list_completion_called: false, instrument_access_check_called: false, begin_node_fetching_called: false }
    }

    pub fn begin_fetch_object(&self, parameters: InstrumentationExecutionStrategyParameters, state: Option<InstrumentationState>) -> InstrumentationContext<()> {
        self.begin_fetch_object_called = true;
        return no_op();
    }

    pub fn begin_complete_object(&self, parameters: InstrumentationExecutionStrategyParameters, state: Option<InstrumentationState>) -> InstrumentationContext<KotlinAny> {
        self.begin_complete_object_called = true;
        return no_op();
    }

    pub fn instrument_data_fetcher(&self, data_fetcher: DataFetcher<KotlinAny>, parameters: InstrumentationFieldFetchParameters, state: Option<InstrumentationState>) -> DataFetcher<KotlinAny> {
        self.instrument_data_fetcher_called = true;
        return default.instrument_data_fetcher(data_fetcher, parameters, state);
    }

    pub fn begin_field_fetch(&self, parameters: InstrumentationFieldFetchParameters, state: Option<InstrumentationState>) -> Option<InstrumentationContext<KotlinAny>> {
        self.begin_field_fetch_called = true;
        return no_op();
    }

    pub fn begin_field_execution(&self, parameters: InstrumentationFieldParameters, state: Option<InstrumentationState>) -> Option<InstrumentationContext<KotlinAny>> {
        self.begin_field_execution_called = true;
        return no_op();
    }

    pub fn request_shadow_field_execution(&self, parameters: InstrumentationFieldParameters, state: Option<InstrumentationState>) -> Option<ShadowFieldExecutionComparison> {
        self.shadow_field_execution_called = true;
        return None;
    }

    pub fn begin_field_completion(&self, parameters: InstrumentationFieldCompleteParameters, state: Option<InstrumentationState>) -> Option<InstrumentationContext<KotlinAny>> {
        self.begin_field_completion_called = true;
        return no_op();
    }

    pub fn begin_field_list_completion(&self, parameters: InstrumentationFieldCompleteParameters, state: Option<InstrumentationState>) -> Option<InstrumentationContext<KotlinAny>> {
        self.begin_field_list_completion_called = true;
        return no_op();
    }

    pub fn instrument_access_check(&self, checker_executor: CheckerExecutor, data_fetching_environment: DataFetchingEnvironment, parameters: InstrumentationExecutionStrategyParameters, state: Option<InstrumentationState>) -> CheckerExecutor {
        self.instrument_access_check_called = true;
        return checker_executor;
    }

    pub fn begin_node_fetching(&self, parameters: InstrumentNodeFetchingParameters, state: Option<InstrumentationState>) -> Option<InstrumentationContext<KotlinAny>> {
        self.begin_node_fetching_called = true;
        return no_op();
    }
}
