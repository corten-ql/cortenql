//! Creating, transforming and combining deferreds.
//!
//! A new pending deferred belongs to the job of the current request (see `coroutine_context`), so
//! cancelling the request cancels what is still pending. A transformation that panics cancels the
//! request and its own result, so that nobody waits forever.
// Ported from core/shared/deferred/src/main/kotlin/viaduct/deferred/DeferredExtensions.kt
//
// Kotlin lambdas that may throw return an `Outcome` here. `CompletionHandlerException`
// handling has no direct counterpart. It marks a callback that failed with a JVM `Error`,
// which in Rust is a panic: a pending transformation that panics cancels the request and its
// own result, so no waiter hangs. `CompletionException` and `ExecutionException` wrappers do
// not exist, so nothing needs unwrapping.
use std::any::Any;
use std::fmt;
use std::future::Future;
use std::panic::{catch_unwind, resume_unwind, AssertUnwindSafe};
use std::pin::Pin;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::task::{Context, Poll, Waker};

use cortenql_errors::throwable::{CortenQLException, Throwable};
use futures_util::future::BoxFuture;
use tokio::task::AbortHandle;

use crate::deferred::coroutine_context::{
    current_request_parent_job_or_null, thread_local_owning_job_or_null, CoroutineContext,
};
use crate::deferred::deferred::{AnyDeferred, CompletableDeferred, Deferred, Outcome};
use crate::deferred::job::Job;

/// What a deferred can hold. Every reader gets a clone, possibly on another thread.
pub trait Value: Clone + Send + 'static {}
impl<T: Clone + Send + 'static> Value for T {}

/// A pending deferred owned by the current request parent job, if there is one. If that job was cancelled, the
/// deferred is cancelled right away.
///
/// Upstream, a deferred of a cancelled request has no owner and stays pending. Derived deferreds refer to each
/// other until they end, so here nothing would ever free them and what their callbacks have.
pub fn completable_deferred<T: Value>() -> CompletableDeferred<T> {
    let parent = current_request_parent_job_or_null();
    CompletableDeferred::new(parent.as_ref())
}

/// A deferred that already has this outcome. It has no owner, since nothing is pending.
fn settled<T: Value>(outcome: Outcome<T>) -> Deferred<T> {
    let d = CompletableDeferred::new(None);
    d.complete_with(outcome);
    d.into()
}
/// A deferred that already has this value.
pub fn completed_deferred<T: Value>(value: T) -> Deferred<T> {
    settled(Ok(value))
}
/// A deferred that already failed.
pub fn exceptional_deferred<T: Value>(failure: Throwable) -> Deferred<T> {
    settled(Err(failure))
}
/// A deferred that is already cancelled.
/// `cause` should be a cancellation exception.
pub fn cancelled_deferred<T: Value>(cause: Throwable) -> Deferred<T> {
    settled(Err(cause))
}
/// Kotlin: `Result.toDeferred()`.
#[cfg(test)]
pub(crate) fn to_deferred<T: Value>(result: Outcome<T>) -> Deferred<T> {
    settled(result)
}

/// Identifies a cancellation caused by a fatal failure in asynchronous code.
#[derive(Debug, Clone)]
pub struct FatalCompletionCancellationException(Throwable);
impl FatalCompletionCancellationException {
    /// Wraps the failure that made the request fail.
    pub fn new(failure: Throwable) -> Self {
        Self(failure)
    }
}
impl fmt::Display for FatalCompletionCancellationException {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Fatal asynchronous failure. Cancelling request scope.")
    }
}
impl std::error::Error for FatalCompletionCancellationException {}
impl CortenQLException for FatalCompletionCancellationException {
    fn is_cancellation(&self) -> bool {
        true
    }
    fn throwable_cause(&self) -> Option<&Throwable> {
        Some(&self.0)
    }
}

/// The cancellation for a panic.
pub fn fatal_cancellation(payload: &(dyn Any + Send)) -> Throwable {
    let text = payload
        .downcast_ref::<&'static str>()
        .map(|s| (*s).to_owned())
        .or_else(|| payload.downcast_ref::<String>().cloned())
        .unwrap_or_default();
    FatalCompletionCancellationException::new(Throwable::message(text)).into()
}

/// Runs user code from a completion callback. A panic cancels the request and `target`.
fn guarded<R, T: Value>(
    target: &CompletableDeferred<T>,
    request_job: Option<&Job>,
    block: impl FnOnce() -> R,
) -> Option<R> {
    match catch_unwind(AssertUnwindSafe(block)) {
        Ok(result) => Some(result),
        Err(payload) => {
            let cancellation = fatal_cancellation(&*payload);
            if let Some(job) = request_job {
                job.cancel(cancellation.clone());
            }
            target.cancel(cancellation);
            None
        }
    }
}

/// The execution that registers a completion callback. Capture it at registration, because
/// the callback can run on another thread.
#[derive(Debug, Clone)]
pub struct CompletionCaller(Option<Job>);
impl CompletionCaller {
    /// Captures the job that owns the code running on this thread right now.
    pub fn capture() -> Self {
        Self(thread_local_owning_job_or_null())
    }
    /// The failure, if it is the caller's own cancellation: control flow, not a source outcome.
    pub fn control_flow_cancellation(&self, failure: Option<&Throwable>) -> Option<Throwable> {
        let cancelled = self.0.as_ref().is_some_and(Job::is_cancelled);
        failure.filter(|f| cancelled && f.is_cancellation()).cloned()
    }
}

impl<T: Value> Deferred<T> {
    /// Derives a deferred from this one's outcome. `next` settles the target.
    fn derive<R: Value>(
        &self,
        next: impl FnOnce(&Outcome<T>, &CompletableDeferred<R>, Option<&Job>) + Send + 'static,
    ) -> Deferred<R> {
        let request_job = current_request_parent_job_or_null();
        let target = completable_deferred::<R>();
        let d = target.clone();
        self.invoke_on_completion(move |outcome| next(outcome, &d, request_job.as_ref()));
        target.into()
    }

    /// Transforms a successful value. Failures and cancellation pass through.
    pub fn then_apply<R: Value>(&self, transform: impl FnOnce(T) -> Outcome<R> + Send + 'static) -> Deferred<R> {
        if let Some(outcome) = self.get_completed() {
            return settled(outcome.and_then(transform));
        }
        self.derive(move |outcome, d, request_job| {
            let outcome = outcome.clone();
            if let Some(result) = guarded(d, request_job, || outcome.and_then(transform)) {
                d.complete_with(result);
            }
        })
    }

    /// Observes every outcome of the source while the calling execution remains active.
    pub fn handle<U: Value>(&self, handler: impl FnOnce(Outcome<T>) -> Outcome<U> + Send + 'static) -> Deferred<U> {
        let caller = CompletionCaller::capture();
        if let Some(outcome) = self.get_completed() {
            if let Some(cause) = caller.control_flow_cancellation(outcome.as_ref().err()) {
                return cancelled_deferred(cause);
            }
            return settled(handler(outcome));
        }
        self.derive(move |outcome, d, request_job| {
            // The source can be cancelled before the result during request cleanup.
            if d.is_cancelled() || request_job.is_some_and(Job::is_cancelled) {
                return;
            }
            if let Some(cause) = caller.control_flow_cancellation(outcome.as_ref().err()) {
                d.cancel(cause);
                return;
            }
            let outcome = outcome.clone();
            if let Some(result) = guarded(d, request_job, || handler(outcome)) {
                d.complete_with(result);
            }
        })
    }

    /// Chains another deferred. Cancelling the result cancels the inner one.
    pub fn then_compose<R: Value>(&self, f: impl FnOnce(T) -> Outcome<Deferred<R>> + Send + 'static) -> Deferred<R> {
        if let Some(outcome) = self.get_completed() {
            return outcome.and_then(f).unwrap_or_else(exceptional_deferred);
        }
        self.derive(move |outcome, d, request_job| {
            let outcome = outcome.clone();
            if let Some(inner) = guarded(d, request_job, || outcome.and_then(f)) {
                follow(inner, d);
            }
        })
    }

    /// Recovers from a failure, but never from cancellation.
    pub fn exceptionally(&self, fallback: impl FnOnce(Throwable) -> Outcome<T> + Send + 'static) -> Deferred<T> {
        let recover = move |outcome: Outcome<T>| match outcome {
            Err(e) if !e.is_cancellation() => fallback(e),
            other => other,
        };
        if let Some(outcome) = self.get_completed() {
            return settled(recover(outcome));
        }
        self.derive(move |outcome, d, request_job| {
            let outcome = outcome.clone();
            if let Some(result) = guarded(d, request_job, || recover(outcome)) {
                d.complete_with(result);
            }
        })
    }

    /// Recovers from a failure with another deferred, but never from cancellation.
    pub fn exceptionally_compose(
        &self,
        fallback: impl FnOnce(Throwable) -> Outcome<Deferred<T>> + Send + 'static,
    ) -> Deferred<T> {
        let recover = move |outcome: Outcome<T>| match outcome {
            Err(e) if !e.is_cancellation() => fallback(e),
            other => Ok(settled(other)),
        };
        if let Some(outcome) = self.get_completed() {
            return recover(outcome).unwrap_or_else(exceptional_deferred);
        }
        self.derive(move |outcome, d, request_job| {
            let outcome = outcome.clone();
            if let Some(inner) = guarded(d, request_job, || recover(outcome)) {
                follow(inner, d);
            }
        })
    }

    /// Combines two values. `other` is only observed after this one succeeds, and neither
    /// cancels the other.
    #[cfg(test)]
    pub(crate) fn then_combine<U: Value, R: Value>(
        &self,
        other: &Deferred<U>,
        combiner: impl FnOnce(T, U) -> Outcome<R> + Send + 'static,
    ) -> Deferred<R> {
        let other = other.clone();
        self.then_compose(move |t| Ok(other.then_apply(move |u| combiner(t, u))))
    }
}

/// Settles `target` with the outcome of `inner`, and cancels `inner` along with `target`.
fn follow<R: Value>(inner: Outcome<Deferred<R>>, target: &CompletableDeferred<R>) {
    let inner = match inner {
        Ok(inner) => inner,
        Err(e) => {
            target.complete_exceptionally(e);
            return;
        }
    };
    let cancelled = inner.clone();
    target.invoke_on_completion(move |outcome| {
        if let Some(cause) = outcome.as_ref().err().filter(|e| e.is_cancellation()) {
            cancelled.cancel(cause.clone());
        }
    });
    let target = target.clone();
    inner.invoke_on_completion(move |outcome| {
        target.complete_with(outcome.clone());
    });
}

#[cfg(test)]
/// A value that may already be available.
pub enum MaybeDeferred<T> {
    /// Available now.
    Value(T),
    /// Arrives later.
    Deferred(Deferred<T>),
}

#[cfg(test)]
/// Runs `block` and handles its outcome, waiting only if it returned a deferred.
/// Kotlin: the top-level `handle`.
pub fn handle<T: Value, U: Value>(
    block: impl FnOnce() -> Outcome<MaybeDeferred<T>>,
    handler: impl FnOnce(Outcome<T>) -> Outcome<U> + Send + 'static,
) -> Outcome<MaybeDeferred<U>> {
    match block() {
        Ok(MaybeDeferred::Deferred(d)) => Ok(MaybeDeferred::Deferred(d.handle(handler))),
        Ok(MaybeDeferred::Value(v)) => handler(Ok(v)).map(MaybeDeferred::Value),
        Err(e) => handler(Err(e)).map(MaybeDeferred::Value),
    }
}

#[cfg(test)]
/// Runs a future as a deferred owned by the current request. Kotlin: `asDeferred` on a
/// `CompletionStage`.
///
/// The future is polled once right away, so one that is ready needs no task. Otherwise it
/// continues on the current Tokio runtime, and cancelling the deferred aborts it. A panic
/// cancels the request, and resumes on the caller if it happens right away.
pub fn as_deferred<T, F>(future: F) -> Deferred<T>
where
    T: Value,
    F: Future<Output = Outcome<T>> + Send + 'static,
{
    as_deferred_with(future, true, |task| tokio::spawn(task).abort_handle())
}

/// Like [`as_deferred`], but `spawn` starts the task. The future is only polled right away if
/// `start_here` is set.
pub fn as_deferred_with<T, F>(
    future: F,
    start_here: bool,
    spawn: impl FnOnce(BoxFuture<'static, ()>) -> AbortHandle,
) -> Deferred<T>
where
    T: Value,
    F: Future<Output = Outcome<T>> + Send + 'static,
{
    let request_job = current_request_parent_job_or_null();
    let mut future: Pin<Box<F>> = Box::pin(future);
    if start_here {
        let mut cx = Context::from_waker(Waker::noop());
        match catch_unwind(AssertUnwindSafe(|| future.as_mut().poll(&mut cx))) {
            Ok(Poll::Ready(outcome)) => return settled(outcome),
            Ok(Poll::Pending) => {}
            Err(payload) => {
                if let Some(job) = &request_job {
                    job.cancel(fatal_cancellation(&*payload));
                }
                resume_unwind(payload);
            }
        }
    }

    let target = completable_deferred::<T>();
    let d = target.clone();
    let task = CoroutineContext::current().unwrap_or_default().scope(async move {
        let polled = std::future::poll_fn(|cx| match catch_unwind(AssertUnwindSafe(|| future.as_mut().poll(cx))) {
            Ok(poll) => poll.map(Ok),
            Err(payload) => Poll::Ready(Err(payload)),
        });
        match polled.await {
            Ok(outcome) => {
                d.complete_with(outcome);
            }
            Err(payload) => {
                let cancellation = fatal_cancellation(&*payload);
                if let Some(job) = &request_job {
                    job.cancel(cancellation.clone());
                }
                d.cancel(cancellation);
            }
        }
    });
    let task = spawn(Box::pin(task));
    target.invoke_on_completion(move |outcome| {
        if outcome.as_ref().is_err_and(|e| e.is_cancellation()) {
            task.abort();
        }
    });
    target.into()
}

/// Completes when every input has ended, with the first failure if there was one. A failure
/// does not cancel the other inputs, but cancelling the result does.
pub fn wait_all_deferreds(deferreds: Vec<Arc<dyn AnyDeferred>>) -> Deferred<()> {
    if deferreds.iter().all(|d| d.is_completed()) {
        return settled(deferreds.iter().find_map(|d| d.failure()).map_or(Ok(()), Err));
    }
    let result = completable_deferred::<()>();
    let inputs: Vec<_> = deferreds.to_vec();
    result.invoke_on_completion(move |outcome| {
        if let Some(cause) = outcome.as_ref().err().filter(|e| e.is_cancellation()) {
            for d in inputs.iter().filter(|d| !d.is_completed()) {
                d.cancel(cause.clone());
            }
        }
    });
    let remaining = Arc::new(AtomicUsize::new(deferreds.len()));
    let first_failure = Arc::new(Mutex::new(None::<Throwable>));
    for d in deferreds {
        let (remaining, first_failure) = (remaining.clone(), first_failure.clone());
        let result = result.clone();
        d.on_end(Box::new(move |failure| {
            let lock = || first_failure.lock().unwrap_or_else(|e| e.into_inner());
            if let Some(failure) = failure {
                lock().get_or_insert_with(|| failure.clone());
            }
            if remaining.fetch_sub(1, Ordering::AcqRel) == 1 {
                let failure = lock().take();
                result.complete_with(failure.map_or(Ok(()), Err));
            }
        }));
    }
    result.into()
}
