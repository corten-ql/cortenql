// Draft only. Source core/engine/api/src/test/kotlin/viaduct/engine/api/instrumentation/ChainedModernGJInstrumentationTest.kt
use std::collections::{HashMap, HashSet};
use crate::incremental_execution_result::IncrementalExecutionResult;
use crate::chained_modern_gj_instrumentation::ChainedModernGJInstrumentation;
use crate::i_viaduct_instrumentation::IncrementalExecutionInstrumentationContext;
use crate::i_viaduct_instrumentation::ViaductInstrumentationBase;
use crate::viaduct_modern_gj_instrumentation::ViaductModernGJInstrumentation;
use crate::checker_executor::CheckerExecutor;
use crate::shadow_field_execution::ShadowFieldExecutionComparison;
use crate::shadow_field_execution::ShadowFieldExecutionResults;

// Kotlin line 34
pub struct ChainedModernGJInstrumentationTest {

}

impl ChainedModernGJInstrumentationTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn execution_group_result_transforms_compose_with_isolated_instrumentation_states(&self) {
        let states = todo!("translate CallExpression at Kotlin line 37");
        let parameters = mockk();
        let first = todo!("translate ObjectLiteralExpression at Kotlin line 39");
        let error = graphql.graph_ql_error.new_error().message("invalid value".to_owned()).build();
        let second = todo!("translate ObjectLiteralExpression at Kotlin line 52");
        let chained = ChainedModernGJInstrumentation::new(vec![first.as_standard_instrumentation(), second.as_standard_instrumentation(), ViaductModernGJInstrumentation::from_standard_instrumentation(SimplePerformantInstrumentation::instance)]);
        let state = todo!("translate SafeQualifiedExpression at Kotlin line 72");
        let original = ExecutionResult::new_execution_result()::data(map_of(todo!("translate BinaryExpression at Kotlin line 73")))::build();
        let result = chained.instrument_execution_group_result(original, parameters, state);
        assert_eq!(map_of(todo!("translate BinaryExpression at Kotlin line 77")), result.get_data());
        assert_eq!(vec![error], result.errors);
        assert_eq!(map_of(todo!("translate BinaryExpression at Kotlin line 79")), original.get_data());
        assert_same(original, ViaductInstrumentationBase::new()::as_standard_instrumentation()::instrument_execution_group_result(original, parameters, None));
    }

    pub fn set_up(&self) -> Inferred { MockKAnnotations::init(self) }

    pub fn tear_down(&self) -> Inferred { unmockk_all() }

    pub fn chained_instrumentation_forwards_initial_results_updates_and_completion_to_every_observer(&self) {
        let parameters = mockk();
        let initial = mockk();
        let update = mockk();
        let failure = IllegalStateException::new("deferred failure".to_owned());
        let states = todo!("translate CallExpression at Kotlin line 95");
        let contexts = todo!("translate CallExpression at Kotlin line 96");
        let delegates = states.todo!("translate CallExpression at Kotlin line 97");
        let chained = ChainedModernGJInstrumentation::new(delegates);
        let state = todo!("translate SafeQualifiedExpression at Kotlin line 104");
        let context = require_not_null(chained.begin_incremental_execution(parameters, state));
        context.on_initial_result(initial);
        context.on_update(update);
        context.on_completed(failure);
        contexts.todo!("translate CallExpression at Kotlin line 111");
        assert_null(ChainedModernGJInstrumentation::new(vec![])::begin_incremental_execution(parameters, None));
    }

    pub fn chained_observers_can_each_implement_only_the_callback_they_need(&self) {
        let initial = mockk();
        let update = mockk();
        let failure = IllegalStateException::new("deferred failure".to_owned());
        let events = vec![];
        let observers = vec![todo!("translate ObjectLiteralExpression at Kotlin line 126"), todo!("translate ObjectLiteralExpression at Kotlin line 131"), todo!("translate ObjectLiteralExpression at Kotlin line 136")];
        let delegates = observers.todo!("translate CallExpression at Kotlin line 142");
        let context = require_not_null(ChainedModernGJInstrumentation::new(delegates)::begin_incremental_execution(mockk(), None));
        context.on_initial_result(initial);
        context.on_update(update);
        context.on_completed(failure);
        assert_eq!(vec![initial, update, failure], events);
    }

    pub fn begin_fetch_object_delegates_to_all_instrumentations(&self) {
        let parameters = mockk();
        let state1 = todo!("translate ObjectLiteralExpression at Kotlin line 162");
        let state2 = todo!("translate ObjectLiteralExpression at Kotlin line 163");
        let context1 = mockk();
        let context2 = mockk();
        let instr1 = todo!("translate CallExpression at Kotlin line 167");
        let instr2 = todo!("translate CallExpression at Kotlin line 171");
        let chained = ChainedModernGJInstrumentation::new(vec![instr1, instr2]);
        let state = todo!("translate SafeQualifiedExpression at Kotlin line 177");
        let result = chained.begin_fetch_object(parameters, state);
        assert_not_null(result);
        todo!("translate CallExpression at Kotlin line 181");
        todo!("translate CallExpression at Kotlin line 182");
    }

    pub fn begin_complete_object_delegates_to_all_instrumentations(&self) {
        let parameters = mockk();
        let state1 = todo!("translate ObjectLiteralExpression at Kotlin line 188");
        let state2 = todo!("translate ObjectLiteralExpression at Kotlin line 189");
        let context1 = mockk();
        let context2 = mockk();
        let instr1 = todo!("translate CallExpression at Kotlin line 193");
        let instr2 = todo!("translate CallExpression at Kotlin line 197");
        let chained = ChainedModernGJInstrumentation::new(vec![instr1, instr2]);
        let state = todo!("translate SafeQualifiedExpression at Kotlin line 203");
        let result = chained.begin_complete_object(parameters, state);
        assert_not_null(result);
        todo!("translate CallExpression at Kotlin line 207");
        todo!("translate CallExpression at Kotlin line 208");
    }

    pub fn shadow_field_execution_comparisons_compose_across_instrumentations(&self) {
        let parameters = mockk();
        let state1 = todo!("translate ObjectLiteralExpression at Kotlin line 214");
        let state2 = todo!("translate ObjectLiteralExpression at Kotlin line 215");
        let results = mockk();
        let comparison1 = todo!("translate CallExpression at Kotlin line 217");
        let comparison2 = todo!("translate CallExpression at Kotlin line 220");
        let instr1 = todo!("translate CallExpression at Kotlin line 223");
        let instr2 = todo!("translate CallExpression at Kotlin line 227");
        let chained = ChainedModernGJInstrumentation::new(vec![instr1, instr2]);
        let state = todo!("translate SafeQualifiedExpression at Kotlin line 233");
        let combined_comparison = require_not_null(chained.request_shadow_field_execution(parameters, state));
        combined_comparison.compare(results);
        todo!("translate CallExpression at Kotlin line 239");
        todo!("translate CallExpression at Kotlin line 240");
    }

    pub fn shadow_field_execution_comparison_returns_null_when_none_are_requested(&self) {
        assert_null(ShadowFieldExecutionComparison::combine(vec![]));
    }

    pub fn shadow_field_execution_comparison_returns_a_single_comparison_unchanged(&self) {
        let comparison = todo!("translate CallExpression at Kotlin line 250");
        assert_same(comparison, ShadowFieldExecutionComparison::combine(vec![comparison]));
    }

    pub fn shadow_field_execution_comparison_sends_results_to_every_successful_comparison(&self) {
        let outcome = ShadowFieldExecutionResults::Outcome::new(Result::success("raw value".to_owned()), vec![]);
        let results = ShadowFieldExecutionResults::new(outcome, outcome);
        let observed_results = vec![];
        let combined_comparison = require_not_null(ShadowFieldExecutionComparison::combine(vec![todo!("translate CallExpression at Kotlin line 275"), todo!("translate CallExpression at Kotlin line 276")]));
        combined_comparison.compare(results);
        assert_eq!(vec![results, results], observed_results);
    }

    pub fn instrument_access_check_chains_all_instrumentations(&self) {
        let parameters = mockk();
        let dfe = mockk();
        let state1 = todo!("translate ObjectLiteralExpression at Kotlin line 290");
        let state2 = todo!("translate ObjectLiteralExpression at Kotlin line 291");
        let initial_checker = mockk();
        let intermediate_checker = mockk();
        let final_checker = mockk();
        let instr1 = todo!("translate CallExpression at Kotlin line 296");
        let instr2 = todo!("translate CallExpression at Kotlin line 300");
        let chained = ChainedModernGJInstrumentation::new(vec![instr1, instr2]);
        let state = todo!("translate SafeQualifiedExpression at Kotlin line 306");
        let result = chained.instrument_access_check(initial_checker, dfe, parameters, state);
        assert_not_null(result);
        todo!("translate CallExpression at Kotlin line 310");
        todo!("translate CallExpression at Kotlin line 311");
    }
}
