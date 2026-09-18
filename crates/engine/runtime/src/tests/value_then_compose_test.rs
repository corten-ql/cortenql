// Draft only. Source core/engine/runtime/src/test/kotlin/viaduct/engine/runtime/ValueThenComposeTest.kt
use std::collections::{HashMap, HashSet};
use vd_shared_deferred::thread_local_coroutine_context_manager::RequestParentJobContextElement;
use vd_shared_deferred::thread_local_coroutine_context_manager::ThreadLocalCoroutineContextManager;
use vd_shared_deferred::deferred_extensions::completable_deferred;
use vd_shared_deferred::thread_local_coroutine_context_manager::current_request_parent_job_or_null;
use vd_shared_deferred::deferred_extensions::then_compose;
use crate::request_scope::RequestScope;

// Kotlin line 45
pub struct ValueThenComposeTest {
    failure: Inferred,
    cancellation: Inferred,
    wrapped_failure: Inferred,
    wrapped_cancellation: Inferred,
    source_outcomes: Vec<(String, Box<dyn Fn(CompletableDeferred<Option<i32>>) -> ()>)>,
    block_outcomes: Vec<(String, Box<dyn Fn() -> (Value<Option<i32>>, Box<dyn Fn() -> ()>)>)>,
}

impl ValueThenComposeTest {
    pub fn new() -> Self {
        Self { failure: IllegalStateException::new("failure".to_owned()), cancellation: CancellationException::new("cancel".to_owned()), wrapped_failure: CompletionException::new(self.failure), wrapped_cancellation: CompletionException::new(self.cancellation), source_outcomes: vec![todo!("translate BinaryExpression at Kotlin line 52"), todo!("translate BinaryExpression at Kotlin line 53"), todo!("translate BinaryExpression at Kotlin line 54"), todo!("translate BinaryExpression at Kotlin line 55"), todo!("translate BinaryExpression at Kotlin line 56"), todo!("translate BinaryExpression at Kotlin line 57")], block_outcomes: vec![todo!("translate BinaryExpression at Kotlin line 60"), todo!("translate BinaryExpression at Kotlin line 61"), todo!("translate BinaryExpression at Kotlin line 62"), todo!("translate BinaryExpression at Kotlin line 63"), todo!("translate BinaryExpression at Kotlin line 64"), todo!("translate BinaryExpression at Kotlin line 65"), todo!("translate BinaryExpression at Kotlin line 66"), todo!("translate BinaryExpression at Kotlin line 67"), todo!("translate BinaryExpression at Kotlin line 68"), todo!("translate BinaryExpression at Kotlin line 69"), todo!("translate BinaryExpression at Kotlin line 70"), todo!("translate BinaryExpression at Kotlin line 71"), todo!("translate BinaryExpression at Kotlin line 72"), todo!("translate BinaryExpression at Kotlin line 73"), todo!("translate BinaryExpression at Kotlin line 74"), todo!("translate BinaryExpression at Kotlin line 75")] }
    }

    fn pending(&self, finish: Box<dyn Fn(CompletableDeferred<Option<i32>>) -> ()>) -> (Value<Option<i32>>, Box<dyn Fn() -> ()>) {
        let deferred = CompletableDeferred::new();
        return todo!("translate BinaryExpression at Kotlin line 85");
    }

    fn compose<T, U>(&self, reference: bool, source: Deferred<T>, value: Value<T>, block: Box<dyn Fn(Option<T>, Option<KotlinError>) -> Value<U>>) -> Value<U> { if reference {
        Value::from_deferred(source.handle(block).todo!("translate CallExpression at Kotlin line 95"));
    } else {
        value.then_compose(block);
    } }

    fn scenario(&self, reference: bool, pre_completed: bool, finish_source: Box<dyn Fn(CompletableDeferred<Option<i32>>) -> ()>, next: Box<dyn Fn() -> (Value<Option<i32>>, Box<dyn Fn() -> ()>)>) -> Outcome {
        let source = CompletableDeferred::new();
        let input = Value::from_deferred(source);
        let calls = vec![];
        let mut finish_inner: Box<dyn Fn() -> ()> = todo!("translate LambdaExpression at Kotlin line 118");
        if pre_completed { finish_source(source) };
        let output = todo!("translate CallExpression at Kotlin line 120");
        if !pre_completed { finish_source(source) };
        let deferred = output.as_deferred();
        let pending = !deferred.is_completed;
        finish_inner();
        let error = deferred.get_completion_exception_or_null();
        return Outcome::new(todo!("translate IsExpression at Kotlin line 131"), pending, deferred.is_cancelled, if error == None { deferred.get_completed() } else { None }, error, calls);
    }

    pub fn matches_the_original_composition_across_source_timing_and_block_outcomes(&self) {
        todo!("translate ForExpression at Kotlin line 136");
    }

    pub fn independent_source_cancellation_reaches_recovery_and_leaves_request_siblings_active(&self) -> Inferred { todo!("translate CallExpression at Kotlin line 148") }

    pub fn cancelled_nested_caller_skips_source_cancellation_completed_on_another_thread(&self) -> Inferred { todo!("translate CallExpression at Kotlin line 175") }

    pub fn composition_registered_after_its_coroutine_finishes_follows_the_default_job(&self) -> Inferred { todo!("translate CallExpression at Kotlin line 211") }

    pub fn source_completion_between_pending_check_and_registration_invokes_the_callback_once(&self) {
        let source = CompletableDeferred::new();
        let input = Value::from_deferred(todo!("translate CallExpression at Kotlin line 259"));
        let mut calls = 0;
        let output = input.todo!("translate CallExpression at Kotlin line 261");
        assert_eq!(8, output.get_completed());
        assert_eq!(1, calls);
    }

    pub fn cancellation_around_linking_preserves_ownership_and_releases_request_children(&self) -> Inferred { todo!("translate CallExpression at Kotlin line 275") }

    pub fn callback_uses_the_completing_thread_and_its_request_context(&self) -> Inferred { todo!("translate CallExpression at Kotlin line 330") }

    pub fn one_request_child_detaches_on_success_or_field_failure_without_cancelling_siblings(&self) -> Inferred { todo!("translate CallExpression at Kotlin line 370") }

    pub fn an_already_cancelled_request_parent_does_not_own_new_composition(&self) -> Inferred { todo!("translate CallExpression at Kotlin line 398") }

    pub fn request_cancellation_discards_returned_and_wrapped_failures_but_direct_critical_throws_escape(&self) -> Inferred { todo!("translate CallExpression at Kotlin line 411") }

    pub fn critical_callback_failures_escape_the_completing_thread(&self) {
        todo!("translate ForExpression at Kotlin line 446");
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct ValueThenComposeTest_Outcome {
    pub sync: bool,
    pub pending_before_inner_completion: bool,
    pub cancelled: bool,
    pub result: Option<i32>,
    pub failure: Option<KotlinError>,
    pub calls: Vec<(Option<i32>, Option<KotlinError>)>,
}

impl ValueThenComposeTest_Outcome {
    pub fn new(sync: bool, pending_before_inner_completion: bool, cancelled: bool, result: Option<i32>, failure: Option<KotlinError>, calls: Vec<(Option<i32>, Option<KotlinError>)>) -> Self {
        Self { sync, pending_before_inner_completion, cancelled, result, failure, calls }
    }
}

pub struct ValueThenComposeTest_GatedDeferred<T> {
    delegate: Deferred<T>,
    before_registration: Box<dyn Fn() -> ()>,
}

impl<T> ValueThenComposeTest_GatedDeferred<T> {
    pub fn new(delegate: Deferred<T>, before_registration: Box<dyn Fn() -> ()>) -> Self {
        Self { delegate, before_registration }
    }

    pub fn invoke_on_completion(&self, handler: CompletionHandler) -> DisposableHandle {
        before_registration();
        return self.delegate.invoke_on_completion(handler);
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ValueThenComposeTest_Boundary {
    BEFORE_SOURCE,
    DURING_CALLBACK,
    BEFORE_INNER_REGISTRATION,
    AFTER_LINKING
}
