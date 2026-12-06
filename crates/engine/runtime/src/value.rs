//! A value that may already be there, may come later, or may be a failure.
use std::fmt;
use std::sync::Arc;

use vd_shared_deferred::deferred::{AnyDeferred, Deferred, Outcome};
use vd_shared_deferred::deferred_extensions::{
    completed_deferred, exceptional_deferred, wait_all_deferreds, CompletionCaller, Value as DeferredValue,
};
use vd_shared_deferred::job::Job;
use vd_shared_deferred::thread_local_coroutine_context_manager::current_request_parent_job_or_null;
use vd_shared_errors::throwable::{IllegalStateException, Throwable};

/// Transforming a value gives a synchronous result where possible.
///
/// The callbacks return an [`Outcome`] because they may fail. For a synchronous value the callback
/// runs at once, and its failure is returned to the caller as `Err`. For an asynchronous value the
/// failure ends up in the new value.
#[derive(Clone)]
pub enum Value<T> {
    Sync(T),
    Failed(Throwable),
    /// Pending when it was created, or cancelled.
    Async(Deferred<T>),
}
use Value::{Async, Failed, Sync};

impl<T: DeferredValue> Value<T> {
    /// Synchronous if the deferred is completed. One that is cancelled stays a cancelled deferred, so
    /// that it is not mistaken for an ordinary failure.
    pub fn from_deferred(deferred: impl Into<Deferred<T>>) -> Self {
        let deferred = deferred.into();
        match deferred.get_completed() {
            Some(Err(failure)) if !failure.is_cancellation() => Failed(failure),
            Some(Ok(value)) => Sync(value),
            _ => Async(deferred),
        }
    }

    /// Kotlin: `fromResult`.
    pub fn from_outcome(outcome: Outcome<T>) -> Self {
        outcome.map_or_else(Failed, Sync)
    }

    /// Transforms a successful value. A failure stays as it is.
    pub fn map<U: DeferredValue>(self, block: impl FnOnce(T) -> Outcome<U> + Send + 'static) -> Outcome<Value<U>> {
        Ok(match self {
            Sync(value) => Sync(block(value)?),
            Failed(failure) => Failed(failure),
            Async(deferred) => Value::from_deferred(deferred.then_apply(block)),
        })
    }

    pub fn flat_map<U: DeferredValue>(
        self,
        block: impl FnOnce(T) -> Outcome<Value<U>> + Send + 'static,
    ) -> Outcome<Value<U>> {
        match self {
            Sync(value) => block(value),
            Failed(failure) => Ok(Failed(failure)),
            Async(deferred) => {
                let composed = deferred.then_compose(|value| block(value).map(|next| next.as_deferred()));
                Ok(Value::from_deferred(composed))
            }
        }
    }

    pub fn as_deferred(&self) -> Deferred<T> {
        match self {
            Sync(value) => completed_deferred(value.clone()),
            Failed(failure) => exceptional_deferred(failure.clone()),
            Async(deferred) => deferred.clone(),
        }
    }

    /// Waits for the value. Kotlin: `await`.
    pub async fn wait(self) -> Outcome<T> {
        match self {
            Sync(value) => Ok(value),
            Failed(failure) => Err(failure),
            Async(deferred) => deferred.await,
        }
    }

    /// Waits for the value and uses `block` instead if it is a failure.
    #[cfg(test)]
    pub(crate) async fn await_or_else(self, block: impl FnOnce(Throwable) -> Outcome<T> + Send + 'static) -> Outcome<T> {
        match self {
            Sync(value) => Ok(value),
            Failed(failure) => block(failure),
            Async(deferred) => deferred.handle(|outcome| outcome.or_else(block)).await,
        }
    }

    /// Fails if the value is still pending.
    pub fn get_completed(&self) -> Outcome<T> {
        match self {
            Sync(value) => Ok(value.clone()),
            Failed(failure) => Err(failure.clone()),
            Async(deferred) => deferred
                .get_completed()
                .unwrap_or_else(|| Err(IllegalStateException("This job has not completed yet".into()).into())),
        }
    }

    /// Replaces a failure.
    pub fn recover(self, block: impl FnOnce(Throwable) -> Outcome<Value<T>> + Send + 'static) -> Outcome<Value<T>> {
        match self {
            Sync(value) => Ok(Sync(value)),
            Failed(failure) => block(failure),
            Async(deferred) => {
                let composed = deferred.exceptionally_compose(|failure| block(failure).map(|next| next.as_deferred()));
                Ok(Value::from_deferred(composed))
            }
        }
    }

    /// Transforms the value or the failure.
    pub fn then_apply<U: DeferredValue>(
        self,
        block: impl FnOnce(Outcome<T>) -> Outcome<U> + Send + 'static,
    ) -> Outcome<Value<U>> {
        Ok(match self {
            Sync(value) => Sync(block(Ok(value))?),
            Failed(failure) => Sync(block(Err(failure))?),
            Async(deferred) => Value::from_deferred(deferred.handle(block)),
        })
    }

    pub fn then_compose<U: DeferredValue>(
        self,
        block: impl FnOnce(Outcome<T>) -> Outcome<Value<U>> + Send + 'static,
    ) -> Outcome<Value<U>> {
        match self {
            Sync(value) => block(Ok(value)),
            Failed(failure) => block(Err(failure)),
            Async(deferred) => {
                let composed = deferred.handle(block).then_compose(|next| Ok(next.as_deferred()));
                Ok(Value::from_deferred(composed))
            }
        }
    }

    /// Runs `block` when the value is there. It is not run if the request is cancelled first.
    pub fn on_completion(self, block: impl FnOnce(Outcome<T>) + Send + 'static) {
        let deferred = match self {
            Sync(value) => return block(Ok(value)),
            Failed(failure) => return block(Err(failure)),
            Async(deferred) => deferred,
        };
        let caller = CompletionCaller::capture();
        let request_job = current_request_parent_job_or_null().filter(Job::is_active);
        deferred.invoke_on_completion(move |outcome| {
            let is_request_cancelled = request_job.as_ref().is_some_and(Job::is_cancelled);
            if !is_request_cancelled && caller.control_flow_cancellation(outcome.as_ref().err()).is_none() {
                block(outcome.clone());
            }
        });
    }

    /// Completes when all values do. A synchronous failure is returned at once, without waiting for
    /// the other values.
    pub fn wait_all(values: &[Value<T>]) -> Value<()> {
        let mut pending: Vec<Arc<dyn AnyDeferred>> = Vec::new();
        for value in values {
            match value {
                Sync(_) => {}
                Failed(failure) => return Failed(failure.clone()),
                Async(deferred) => pending.push(Arc::new(deferred.clone())),
            }
        }
        if pending.is_empty() {
            Sync(())
        } else {
            Value::from_deferred(wait_all_deferreds(pending))
        }
    }
}

/// Failures and deferreds are compared by identity.
impl<T: PartialEq> PartialEq for Value<T> {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Sync(a), Sync(b)) => a == b,
            (Failed(a), Failed(b)) => a == b,
            (Async(a), Async(b)) => a.same(b),
            _ => false,
        }
    }
}
impl<T: fmt::Debug> fmt::Debug for Value<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Sync(value) => f.debug_tuple("Sync").field(value).finish(),
            Failed(failure) => f.debug_tuple("Failed").field(failure).finish(),
            Async(_) => f.write_str("Async"),
        }
    }
}
