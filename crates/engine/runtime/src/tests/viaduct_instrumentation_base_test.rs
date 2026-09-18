// Draft only. Source core/engine/runtime/src/test/kotlin/viaduct/engine/runtime/instrumentation/ViaductInstrumentationBaseTest.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::i_viaduct_instrumentation::IViaductInstrumentation;
use vd_engine_api::i_viaduct_instrumentation::ViaductInstrumentationBase;
use vd_engine_api::i_viaduct_instrumentation::transform_data_fetcher_result;

// Kotlin line 20
pub struct ViaductInstrumentationBaseTest {
    pub subject: WithInstrumentDataFetcher,
}

impl ViaductInstrumentationBaseTest {
    pub fn new() -> Self {
        Self { subject: todo!("translate ObjectLiteralExpression at Kotlin line 22") }
    }

    pub fn transform_result_transforms_non_future_fetcher(&self) {
        let result = self.subject.instrument_data_fetcher(todo!("translate LambdaExpression at Kotlin line 39"), mockk(), None).get(mockk());
        assert_eq!("result transformed".to_owned(), result);
    }

    pub fn transform_result_transforms_future_fetcher(&self) {
        let result = self.subject.instrument_data_fetcher(todo!("translate LambdaExpression at Kotlin line 51"), mockk(), None).get(mockk());
        assert(todo!("translate IsExpression at Kotlin line 55"));
        assert_eq!("result transformed".to_owned(), (todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 56")).join());
    }

    pub fn transforms_synchronous_null_results(&self) {
        let result = todo!("translate CallExpression at Kotlin line 61");
        assert_eq!("transformed".to_owned(), result);
    }

    pub fn waits_for_both_fetcher_and_transformation_futures(&self) {
        let fetched = CompletableFuture::new();
        let transformed = CompletableFuture::new();
        let result = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 73");
        assert_false(result.to_completable_future().is_done);
        fetched.complete("fetched".to_owned());
        assert_false(result.to_completable_future().is_done);
        transformed.complete("transformed".to_owned());
        assert_eq!("transformed".to_owned(), result.to_completable_future().join());
    }

    pub fn propagates_transformation_future_failures(&self) {
        let failure = IllegalStateException::new("transformation failed".to_owned());
        let result = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 89");
        let thrown = todo!("translate CallExpression at Kotlin line 93");
        assert_same(failure, thrown.cause);
    }
}
