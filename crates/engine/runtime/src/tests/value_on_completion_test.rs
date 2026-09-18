// Draft only. Source core/engine/runtime/src/test/kotlin/viaduct/engine/runtime/execution/ValueOnCompletionTest.kt
use std::collections::{HashMap, HashSet};
use vd_shared_deferred::thread_local_coroutine_context_manager::ThreadLocalCoroutineContextManager;
use vd_shared_deferred::deferred_extensions::completable_deferred;
use vd_shared_deferred::thread_local_coroutine_context_manager::current_request_parent_job_or_null;
use crate::value::Value;

// Kotlin line 38
pub struct ValueOnCompletionTest {

}

impl ValueOnCompletionTest {
    pub fn new() -> Self {
        Self {  }
    }

    fn observe(&self, observer: Observer, block: Box<dyn Fn(Option<i32>, Option<KotlinError>) -> ()>) {
        todo!("translate WhenExpression at Kotlin line 53");
    }

    fn fixture(&self, timing: Timing, outcome: Outcome, failure: KotlinError, cancellation: CancellationException) -> (Value<Option<i32>>, Box<dyn Fn() -> ()>) {
        let source = CompletableDeferred::new();
        let finish = todo!("translate LambdaExpression at Kotlin line 66");
        let value: Value<Option<i32>> = if timing == Timing::sync {
            todo!("translate WhenExpression at Kotlin line 76");
        } else {
            Value::from_deferred(source);
        };
        if timing == Timing::before_registration { finish() };
        return todo!("translate BinaryExpression at Kotlin line 86");
    }

    pub fn completion_matches_discarded_then_apply(&self, timing: Timing, outcome: Outcome) {
        let failure = IllegalStateException::new("source failed".to_owned());
        let cancellation = CancellationException::new("source cancelled".to_owned());
        let expected = todo!("translate WhenExpression at Kotlin line 97");
        Observer::entries::todo!("translate CallExpression at Kotlin line 103");
    }

    pub fn callback_failures_preserve_synchronous_and_asynchronous_policy(&self, timing: Timing, callback_failure: CallbackFailure) {
        let failure = todo!("translate WhenExpression at Kotlin line 119");
        Observer::entries::todo!("translate CallExpression at Kotlin line 125");
    }

    pub fn observer_creates_no_request_child_and_callback_failure_leaves_siblings_active(&self) { todo!("translate CallExpression at Kotlin line 150") }

    pub fn request_cleanup_cancels_a_parented_source_without_calling_the_observer(&self, observer: Observer) { todo!("translate CallExpression at Kotlin line 175") }

    pub fn request_cleanup_skips_the_observer_without_cancelling_an_external_source(&self, observer: Observer) { todo!("translate CallExpression at Kotlin line 190") }

    pub fn cancelled_caller_skips_source_cancellation_including_completion_on_another_thread(&self, timing: Timing) { todo!("translate CallExpression at Kotlin line 207") }

    pub fn observer_registered_after_its_coroutine_finishes_follows_the_default_job(&self, observer: Observer) { todo!("translate CallExpression at Kotlin line 237") }

    pub fn registration_racing_with_completion_invokes_the_callback_at_most_once(&self) {
        let executor = Executors::new_fixed_thread_pool(2);
        todo!("translate TryExpression at Kotlin line 264");
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ValueOnCompletionTest_Observer {
    DISCARDED_THEN_APPLY,
    ON_COMPLETION
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ValueOnCompletionTest_Timing {
    SYNC,
    BEFORE_REGISTRATION,
    AFTER_REGISTRATION
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ValueOnCompletionTest_Outcome {
    VALUE,
    NULL,
    FAILURE,
    CANCELLATION
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ValueOnCompletionTest_CallbackFailure {
    EXCEPTION,
    CANCELLATION,
    COMPLETION_HANDLER_EXCEPTION,
    ERROR
}

pub struct ValueOnCompletionTest_Companion {

}

impl ValueOnCompletionTest_Companion {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn completion_cases(&self) -> Stream<Arguments> { Timing::entries::todo!("translate CallExpression at Kotlin line 299")::stream() }

    pub fn callback_failure_cases(&self) -> Stream<Arguments> { Timing::entries::todo!("translate CallExpression at Kotlin line 302")::stream() }
}
