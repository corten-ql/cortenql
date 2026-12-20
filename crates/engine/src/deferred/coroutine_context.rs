//! The context of the code that a thread is running: its job and the job of the request.
//!
//! [`Scoped`] makes a context current around every poll of a future. Code deep inside an execution
//! then finds the job that owns new work without having it passed along, which is how
//! `deferred_extensions` gives new deferreds an owner.
// Ported from core/shared/deferred/src/main/kotlin/viaduct/deferred/ThreadLocalCoroutineContextManager.kt
//
// A `ThreadContextElement` installs its thread-local whenever a coroutine resumes and restores
// it on suspension. `CoroutineContext::scope` does the same around every poll of a future.
use std::cell::RefCell;
use std::future::Future;
use std::pin::Pin;
use std::sync::RwLock;
use std::task::{Context, Poll};

#[cfg(test)]
use cortenql_errors::throwable::IllegalStateException;

use crate::deferred::job::Job;

/// The elements of a coroutine context that Viaduct reads.
#[derive(Debug, Clone, Default)]
pub struct CoroutineContext {
    /// The job of the running coroutine.
    pub job: Option<Job>,
    /// The root of the hierarchy, which owns work started after `job` has finished.
    pub default_job: Option<Job>,
    /// The top-level job of the incoming request. It isolates failures of its children.
    pub request_parent_job: Option<Job>,
}

thread_local! {
    /// The context that is current on this thread.
    static CURRENT: RefCell<Option<CoroutineContext>> = const { RefCell::new(None) };
}
/// The context for threads that have none. Nothing sets it at the moment, so it is always `None`.
static DEFAULT: RwLock<Option<CoroutineContext>> = RwLock::new(None);

/// Restores the previous context, also when a poll panics.
struct Restore(Option<CoroutineContext>);
impl Drop for Restore {
    fn drop(&mut self) {
        CURRENT.set(self.0.take());
    }
}

impl CoroutineContext {
    /// The context active on this thread, without the default.
    pub fn current() -> Option<Self> {
        CURRENT.with_borrow(Clone::clone)
    }

    /// Runs `block` with this context active.
    pub fn run<R>(&self, block: impl FnOnce() -> R) -> R {
        let _restore = Restore(CURRENT.replace(Some(self.clone())));
        block()
    }

    /// Keeps this context active while `future` runs, on whichever thread polls it.
    pub fn scope<F: Future>(self, future: F) -> Scoped<F> {
        Scoped { context: self, future: Box::pin(future) }
    }
}

/// A future that runs with a [`CoroutineContext`] current. See [`CoroutineContext::scope`].
pub struct Scoped<F> {
    context: CoroutineContext,
    future: Pin<Box<F>>,
}
impl<F: Future> Future for Scoped<F> {
    type Output = F::Output;
    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<F::Output> {
        let this = &mut *self;
        let future = this.future.as_mut();
        this.context.run(|| future.poll(cx))
    }
}

/// Runs `future` with `request_job` as the request parent, keeping the rest of the current
/// context. Kotlin: `withContext(RequestParentJobContextElement(requestJob))`.
#[cfg(test)]
pub fn with_request_parent_job<F: Future>(request_job: Job, future: F) -> Scoped<F> {
    let mut context = CoroutineContext::current().unwrap_or_default();
    context.request_parent_job = Some(request_job);
    context.scope(future)
}

/// Answers questions about the context that is current on this thread.
pub struct ThreadLocalCoroutineContextManager;

impl ThreadLocalCoroutineContextManager {
    /// The context of this thread, or else the default one.
    fn current_or_default() -> Option<CoroutineContext> {
        CoroutineContext::current().or_else(|| DEFAULT.read().unwrap_or_else(|e| e.into_inner()).clone())
    }

    /// The context of this thread, or else the default one. Fails if there is neither.
    #[cfg(test)]
    pub fn get_current_coroutine_context() -> Result<CoroutineContext, IllegalStateException> {
        Self::current_or_default().ok_or_else(|| {
            IllegalStateException::new(
                "Can't get CoroutineContext from the context manager, as no CoroutineContext is \
                 active on this thread and no default CoroutineContext has been set.",
            )
        })
    }

    /// Completion handlers of a finished coroutine still see its context, but new work there
    /// belongs to the default job.
    pub fn get_current_owning_job_or_null() -> Option<Job> {
        let context = Self::current_or_default()?;
        match context.job {
            Some(job) if !job.is_active() && !job.is_cancelled() => Some(context.default_job.unwrap_or(job)),
            job => job.or(context.default_job),
        }
    }

    /// The job of the incoming request, if the current context has one.
    pub fn get_current_request_parent_job_or_null() -> Option<Job> {
        Self::current_or_default()?.request_parent_job
    }
}

/// The current context, with the default job in place of one that is no longer active, so
/// that work started in it has a live parent.
#[cfg(test)]
pub(crate) fn thread_local_coroutine_context() -> Result<CoroutineContext, IllegalStateException> {
    let mut context = ThreadLocalCoroutineContextManager::get_current_coroutine_context()?;
    if !context.job.as_ref().is_some_and(Job::is_active) {
        context.job = context.default_job.clone();
    }
    Ok(context)
}

/// The job that owns work started on this thread right now, if there is a context.
/// See [`ThreadLocalCoroutineContextManager::get_current_owning_job_or_null`].
pub fn thread_local_owning_job_or_null() -> Option<Job> {
    ThreadLocalCoroutineContextManager::get_current_owning_job_or_null()
}

/// The job of the incoming request, if the current context has one.
pub fn current_request_parent_job_or_null() -> Option<Job> {
    ThreadLocalCoroutineContextManager::get_current_request_parent_job_or_null()
}
