// Draft only. Source core/engine/runtime/src/test/kotlin/viaduct/engine/runtime/instrumentation/OptimizedChainedInstrumentationTest.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::i_viaduct_instrumentation::IViaductInstrumentation;
use vd_engine_api::instrument_node_fetching_parameters::InstrumentNodeFetchingParameters;
use vd_engine_api::viaduct_instrumentation_adapter::ViaductInstrumentationAdapter;
use vd_engine_api::i_viaduct_instrumentation::ViaductInstrumentationBase;
use vd_engine_api::checker_executor::CheckerExecutor;
use vd_engine_api::shadow_field_execution::ShadowFieldExecutionComparison;

// Kotlin line 36
pub struct OptimizedChainedInstrumentationTest {
    no_interaction_instrumentation_base: ViaductInstrumentationBase,
    no_interaction_instrumentation: ViaductInstrumentationAdapter,
}

impl OptimizedChainedInstrumentationTest {
    pub fn new() -> Self {
        Self { no_interaction_instrumentation_base: todo!("derive property at Kotlin line 37"), no_interaction_instrumentation: todo!("derive property at Kotlin line 38") }
    }

    pub fn set_up(&self) {
        self.no_interaction_instrumentation = mockk();
        self.no_interaction_instrumentation_base = mockk();
        todo!("translate BinaryExpression at Kotlin line 44");
    }

    pub fn tear_down(&self) -> Inferred { unmockk_all() }

    pub fn test_begin_fetched_object_optimization(&self) {
        let begin_fetch_object_instrumentation = TestBeginFetchObjectInstrumentation::new();
        let optimized = OptimizedChainedInstrumentation::new(vec![begin_fetch_object_instrumentation, self.no_interaction_instrumentation_base]);
        let params = mockk();
        let state = mockk();
        let context = optimized.begin_fetch_object(params, state);
        assert_not_null(context);
        assert(begin_fetch_object_instrumentation.called);
        todo!("translate CallExpression at Kotlin line 75");
    }

    pub fn test_shadow_field_execution_optimization(&self) {
        let instrumentation = TestShadowFieldExecutionInstrumentation::new();
        let optimized = OptimizedChainedInstrumentation::new(vec![instrumentation, self.no_interaction_instrumentation_base]);
        optimized.request_shadow_field_execution(mockk(), mockk());
        assert(instrumentation.called);
        todo!("translate CallExpression at Kotlin line 103");
    }

    pub fn test_begin_complete_object_optimization(&self) {
        let begin_complete_object_instrumentation = TestBeginCompleteObjectInstrumentation::new();
        let optimized = OptimizedChainedInstrumentation::new(vec![begin_complete_object_instrumentation, self.no_interaction_instrumentation_base]);
        let params = mockk();
        let state = mockk();
        let context = optimized.begin_complete_object(params, state);
        assert_not_null(context);
        assert(begin_complete_object_instrumentation.called);
        todo!("translate CallExpression at Kotlin line 131");
    }

    pub fn test_instrument_access_check_optimization(&self) {
        let instrument_access_check_instrumentation = TestInstrumentAccessCheckInstrumentation::new();
        let optimized = OptimizedChainedInstrumentation::new(vec![instrument_access_check_instrumentation, self.no_interaction_instrumentation_base]);
        let params = mockk();
        let state = mockk();
        let checker_executor = mockk();
        let result = optimized.instrument_access_check(checker_executor, mockk(), params, state);
        assert_not_null(result);
        assert(instrument_access_check_instrumentation.called);
        todo!("translate CallExpression at Kotlin line 162");
    }

    pub fn begin_node_fetching_only_calls_participants_and_forwards_their_states_and_callbacks_in_order(&self) {
        let first_context = mockk(true);
        let second_context = mockk(true);
        let first = TestBeginNodeFetchingInstrumentation::new(first_context);
        let without_context = TestBeginNodeFetchingInstrumentation::new(None);
        let second = TestBeginNodeFetchingInstrumentation::new(second_context);
        todo!("translate BinaryExpression at Kotlin line 194");
        todo!("translate BinaryExpression at Kotlin line 195");
        let optimized = OptimizedChainedInstrumentation::new(vec![first, self.no_interaction_instrumentation_base, without_context, second]);
        let state = todo!("translate PostfixExpression at Kotlin line 197").join();
        clear_mocks(self.no_interaction_instrumentation, false);
        let parameters = InstrumentNodeFetchingParameters::new(None, None);
        let context = todo!("translate PostfixExpression at Kotlin line 201");
        let result = Any::new();
        let error = IllegalStateException::new("node failed".to_owned());
        context.on_dispatched();
        context.on_completed(result, error);
        todo!("translate ForExpression at Kotlin line 207");
        todo!("translate CallExpression at Kotlin line 212");
        todo!("translate CallExpression at Kotlin line 218");
    }

    pub fn begin_node_fetching_accepts_no_participants_or_null_participant_contexts(&self) {
        todo!("translate ForExpression at Kotlin line 223");
    }

    pub fn begin_field_fetching_only_calls_participants_and_forwards_their_states_and_callbacks_in_order(&self) {
        let first_context = mockk(true);
        let second_context = mockk(true);
        let first = TestBeginFieldFetchInstrumentation::new(first_context);
        let second = TestBeginFieldFetchInstrumentation::new(second_context);
        todo!("translate BinaryExpression at Kotlin line 258");
        todo!("translate BinaryExpression at Kotlin line 259");
        let optimized = OptimizedChainedInstrumentation::new(vec![first, self.no_interaction_instrumentation_base, second]);
        let state = todo!("translate PostfixExpression at Kotlin line 261").join();
        clear_mocks(self.no_interaction_instrumentation, false);
        let parameters = mockk();
        let context = todo!("translate PostfixExpression at Kotlin line 265");
        let result = Any::new();
        let error = IllegalStateException::new("field failed".to_owned());
        context.on_dispatched();
        context.on_completed(result, error);
        assert_eq!(1, first.calls);
        assert_eq!(1, second.calls);
        assert_same(parameters, first.received_parameters);
        assert_same(parameters, second.received_parameters);
        assert_same(first.state, first.received_state);
        assert_same(second.state, second.received_state);
        todo!("translate CallExpression at Kotlin line 277");
        todo!("translate CallExpression at Kotlin line 283");
    }

    pub fn begin_field_fetching_combines_modern_and_legacy_participants_with_conditional_gating(&self) {
        todo!("translate ForExpression at Kotlin line 288");
    }

    pub fn begin_field_fetching_accepts_no_participants_or_null_participant_contexts(&self) {
        todo!("translate ForExpression at Kotlin line 364");
    }

    pub fn begin_field_fetching_preserves_conditional_instrumentation_enablement(&self) {
        todo!("translate ForExpression at Kotlin line 373");
    }

    pub fn field_execution_preserves_context_fast_paths_and_callbacks(&self) {
        let expected_parameters = mockk();
        assert_context_fast_paths(todo!("translate LambdaExpression at Kotlin line 426"), todo!("translate LambdaExpression at Kotlin line 437"));
    }

    pub fn list_completion_preserves_context_fast_paths_and_callbacks(&self) {
        let expected_parameters = mockk();
        assert_context_fast_paths(todo!("translate LambdaExpression at Kotlin line 445"), todo!("translate LambdaExpression at Kotlin line 456"));
    }

    pub fn legacy_field_fetch_preserves_context_fast_paths_and_callbacks(&self) {
        let expected_parameters = mockk();
        assert_context_fast_paths(todo!("translate LambdaExpression at Kotlin line 465"), todo!("translate LambdaExpression at Kotlin line 476"));
    }

    fn assert_context_fast_paths(&self, participant: Box<dyn Fn(Option<InstrumentationContext<KotlinAny>>) -> ViaductInstrumentationBase>, begin: Box<dyn Fn(OptimizedChainedInstrumentation) -> Option<InstrumentationContext<KotlinAny>>>) {
        assert_same(no_op(), begin(OptimizedChainedInstrumentation::new(vec![])));
        assert_same(no_op(), begin(OptimizedChainedInstrumentation::new(vec![participant(None), participant(no_op())])));
        let first = mockk(true);
        let second = mockk(true);
        let third = mockk(true);
        assert_same(first, begin(OptimizedChainedInstrumentation::new(vec![participant(None), participant(first), participant(no_op())])));
        let optimized = OptimizedChainedInstrumentation::new(vec![participant(first), participant(None), participant(second), participant(no_op()), participant(third), self.no_interaction_instrumentation_base]);
        let result = Any::new();
        let error = IllegalStateException::new("field failed".to_owned());
        let context = todo!("translate PostfixExpression at Kotlin line 497");
        context.on_dispatched();
        context.on_completed(result, error);
        todo!("translate CallExpression at Kotlin line 501");
        todo!("translate CallExpression at Kotlin line 509");
    }

    pub fn hooks_without_participants_return_shared_no_op_contexts(&self) {
        let optimized = OptimizedChainedInstrumentation::new(vec![ViaductInstrumentationBase::new()]);
        assert_same(no_op(), optimized.begin_field_execution(mockk(), None));
        assert_same(no_op(), optimized.begin_field_completion(mockk(), None));
        assert_same(no_op(), optimized.begin_field_list_completion(mockk(), None));
        assert_same(no_op(), optimized.begin_fetch_object(mockk(), None));
        assert_same(no_op(), optimized.begin_complete_object(mockk(), None));
        assert_same(no_op(), optimized.begin_node_fetching(InstrumentNodeFetchingParameters::new(None, None), None));
        assert_same(FieldFetchingInstrumentationContext::noop, optimized.begin_field_fetching(mockk(), None));
    }

    pub fn completion_calls_every_participant_and_returns_the_only_useful_context_directly(&self) {
        let context = mockk();
        let participants = vec![CompletionParticipant::new(no_op()), CompletionParticipant::new(context), CompletionParticipant::new(None)];
        let optimized = OptimizedChainedInstrumentation::new(participants);
        assert_same(context, optimized.begin_field_completion(mockk(), None));
        assert_eq!(vec![1, 1, 1], participants.todo!("translate CallExpression at Kotlin line 532"));
        assert_same(no_op(), OptimizedChainedInstrumentation::new(vec![CompletionParticipant::new(None), CompletionParticipant::new(no_op())])::begin_field_completion(mockk(), None));
    }

    pub fn completion_preserves_callback_order_and_errors_after_filtering_no_op_contexts(&self) {
        let first = mockk(true);
        let second = mockk(true);
        let optimized = OptimizedChainedInstrumentation::new(vec![CompletionParticipant::new(None), CompletionParticipant::new(first), CompletionParticipant::new(no_op()), CompletionParticipant::new(second)]);
        let result = Any::new();
        let error = IllegalStateException::new("completion failed".to_owned());
        let context = todo!("translate PostfixExpression at Kotlin line 546");
        context.on_dispatched();
        context.on_completed(result, error);
        todo!("translate CallExpression at Kotlin line 550");
    }

    pub fn completion_retains_callbacks_for_participants_sharing_the_same_context(&self) {
        let shared = mockk(true);
        let optimized = OptimizedChainedInstrumentation::new(vec![CompletionParticipant::new(shared), CompletionParticipant::new(shared)]);
        todo!("translate PostfixExpression at Kotlin line 563").on_completed(None, None);
        todo!("translate CallExpression at Kotlin line 565");
    }

    pub fn field_fetching_returns_a_lone_modern_context_and_forwards_fetched_values(&self) {
        let delegate = mockk(true);
        let optimized = OptimizedChainedInstrumentation::new(vec![FetchingParticipant::new(None), FetchingParticipant::new(delegate), FetchingParticipant::new(FieldFetchingInstrumentationContext::noop)]);
        let result = Any::new();
        let error = IllegalStateException::new("fetch failed".to_owned());
        let context = todo!("translate PostfixExpression at Kotlin line 577");
        assert_same(delegate, context);
        context.on_dispatched();
        context.on_fetched_value(result);
        context.on_completed(result, error);
        todo!("translate CallExpression at Kotlin line 583");
    }

    pub fn field_fetching_discards_null_and_shared_no_op_modern_contexts(&self) {
        let optimized = OptimizedChainedInstrumentation::new(vec![FetchingParticipant::new(FieldFetchingInstrumentationContext::noop), FetchingParticipant::new(None)]);
        assert_same(FieldFetchingInstrumentationContext::noop, optimized.begin_field_fetching(mockk(), None));
    }

    pub fn shadow_execution_returns_a_lone_comparison_and_preserves_multiple_comparison_order(&self) {
        let events = vec![];
        let first = todo!("translate CallExpression at Kotlin line 602");
        let second = todo!("translate CallExpression at Kotlin line 603");
        todo!("translate NamedFunction at Kotlin line 605");
        assert_same(first, OptimizedChainedInstrumentation::new(vec![participant(first)])::request_shadow_field_execution(mockk(), None));
        assert_null(OptimizedChainedInstrumentation::new(vec![participant(None)])::request_shadow_field_execution(mockk(), None));
        assert_null(OptimizedChainedInstrumentation::new(vec![])::request_shadow_field_execution(mockk(), None));
        todo!("translate PostfixExpression at Kotlin line 616").compare(mockk());
        assert_eq!(vec!["first".to_owned(), "second".to_owned()], events);
    }
}

pub struct OptimizedChainedInstrumentationTest_TestBeginFetchObjectInstrumentation {
    pub called: bool,
}

impl OptimizedChainedInstrumentationTest_TestBeginFetchObjectInstrumentation {
    pub fn new() -> Self {
        Self { called: false }
    }

    pub fn begin_fetch_object(&self, parameters: InstrumentationExecutionStrategyParameters, state: Option<InstrumentationState>) -> InstrumentationContext<()> {
        self.called = true;
        return no_op();
    }
}

pub struct OptimizedChainedInstrumentationTest_TestShadowFieldExecutionInstrumentation {
    pub called: bool,
}

impl OptimizedChainedInstrumentationTest_TestShadowFieldExecutionInstrumentation {
    pub fn new() -> Self {
        Self { called: false }
    }

    pub fn request_shadow_field_execution(&self, parameters: InstrumentationFieldParameters, state: Option<InstrumentationState>) -> Option<ShadowFieldExecutionComparison> {
        self.called = true;
        return None;
    }
}

pub struct OptimizedChainedInstrumentationTest_TestBeginCompleteObjectInstrumentation {
    pub called: bool,
}

impl OptimizedChainedInstrumentationTest_TestBeginCompleteObjectInstrumentation {
    pub fn new() -> Self {
        Self { called: false }
    }

    pub fn begin_complete_object(&self, parameters: InstrumentationExecutionStrategyParameters, state: Option<InstrumentationState>) -> InstrumentationContext<KotlinAny> {
        self.called = true;
        return no_op();
    }
}

pub struct OptimizedChainedInstrumentationTest_TestInstrumentAccessCheckInstrumentation {
    pub called: bool,
}

impl OptimizedChainedInstrumentationTest_TestInstrumentAccessCheckInstrumentation {
    pub fn new() -> Self {
        Self { called: false }
    }

    pub fn instrument_access_check(&self, checker_executor: CheckerExecutor, data_fetching_environment: DataFetchingEnvironment, parameters: InstrumentationExecutionStrategyParameters, state: Option<InstrumentationState>) -> CheckerExecutor {
        self.called = true;
        return checker_executor;
    }
}

pub struct OptimizedChainedInstrumentationTest_TestBeginNodeFetchingInstrumentation {
    context: Option<InstrumentationContext<KotlinAny>>,
    pub state: InstrumentationState,
    pub calls: i32,
    pub received_parameters: Option<InstrumentNodeFetchingParameters>,
    pub received_state: Option<InstrumentationState>,
}

impl OptimizedChainedInstrumentationTest_TestBeginNodeFetchingInstrumentation {
    pub fn new(context: Option<InstrumentationContext<KotlinAny>>) -> Self {
        Self { context, state: todo!("translate ObjectLiteralExpression at Kotlin line 169"), calls: 0, received_parameters: None, received_state: None }
    }

    pub fn create_state(&self, parameters: InstrumentationCreateStateParameters) -> Inferred { self.state }

    pub fn begin_node_fetching(&self, parameters: InstrumentNodeFetchingParameters, state: Option<InstrumentationState>) -> Option<InstrumentationContext<KotlinAny>> {
        todo!("translate PostfixExpression at Kotlin line 180");
        self.received_parameters = parameters;
        self.received_state = state;
        return self.context;
    }
}

pub struct OptimizedChainedInstrumentationTest_TestBeginFieldFetchInstrumentation {
    context: Option<InstrumentationContext<KotlinAny>>,
    pub state: InstrumentationState,
    pub calls: i32,
    pub received_parameters: Option<InstrumentationFieldFetchParameters>,
    pub received_state: Option<InstrumentationState>,
}

impl OptimizedChainedInstrumentationTest_TestBeginFieldFetchInstrumentation {
    pub fn new(context: Option<InstrumentationContext<KotlinAny>>) -> Self {
        Self { context, state: todo!("translate ObjectLiteralExpression at Kotlin line 234"), calls: 0, received_parameters: None, received_state: None }
    }

    pub fn create_state(&self, parameters: InstrumentationCreateStateParameters) -> Inferred { self.state }

    pub fn begin_field_fetch(&self, parameters: InstrumentationFieldFetchParameters, state: Option<InstrumentationState>) -> Option<InstrumentationContext<KotlinAny>> {
        todo!("translate PostfixExpression at Kotlin line 245");
        self.received_parameters = parameters;
        self.received_state = state;
        return self.context;
    }
}

pub struct OptimizedChainedInstrumentationTest_CompletionParticipant {
    context: Option<InstrumentationContext<KotlinAny>>,
    pub calls: i32,
}

impl OptimizedChainedInstrumentationTest_CompletionParticipant {
    pub fn new(context: Option<InstrumentationContext<KotlinAny>>) -> Self {
        Self { context, calls: 0 }
    }

    pub fn begin_field_completion(&self, parameters: InstrumentationFieldCompleteParameters, state: Option<InstrumentationState>) -> Option<InstrumentationContext<KotlinAny>> {
        todo!("translate PostfixExpression at Kotlin line 408");
        return self.context;
    }
}

pub struct OptimizedChainedInstrumentationTest_FetchingParticipant {
    context: Option<FieldFetchingInstrumentationContext>,
}

impl OptimizedChainedInstrumentationTest_FetchingParticipant {
    pub fn new(context: Option<FieldFetchingInstrumentationContext>) -> Self {
        Self { context }
    }

    pub fn begin_field_fetching(&self, parameters: InstrumentationFieldFetchParameters, state: Option<InstrumentationState>) -> Option<FieldFetchingInstrumentationContext> { self.context }
}
