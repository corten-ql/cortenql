//! A value that may already be there, may come later, or may be a failure.
//!
//! Execution uses [`Value`] for the results of fields, so that work that is already done does not pay for a
//! deferred and a suspension. Only a value that is really pending wraps a `Deferred`.
use std::fmt;
use std::sync::Arc;

use cortenql_errors::throwable::{CancellationException, IllegalStateException, Throwable};

use crate::deferred::deferred::{AnyDeferred, Deferred};
use crate::deferred::deferred_extensions::{
    completed_deferred, exceptional_deferred, wait_all_deferreds, CompletionCaller, Value as DeferredValue,
};
use crate::deferred::job::Job;

/// The result of a step of the execution.
pub type Outcome<T> = Result<T, Throwable>;

/// The failure of work that was cancelled.
pub fn cancellation(message: &str) -> Throwable {
    CancellationException::new(message).into()
}

/// A result that is ready, failed or pending.
///
/// Transforming a value that is ready gives one that is ready.
///
/// The callbacks return an [`Outcome`] because they may fail. For a value that is ready the callback
/// runs at once, and its failure is returned to the caller as `Err`. For a pending value the
/// failure ends up in the new value.
#[derive(Clone)]
pub enum Value<T> {
    /// Ready, with success.
    Ready(T),
    /// Ready, with a failure.
    Failed(Throwable),
    /// Pending when it was created, or cancelled.
    Pending(Deferred<T>),
}
use Value::{Failed, Pending, Ready};

impl<T: DeferredValue> Value<T> {
    /// Synchronous if the deferred is completed. One that is cancelled stays a cancelled deferred, so
    /// that it is not mistaken for an ordinary failure.
    pub fn from_deferred(deferred: impl Into<Deferred<T>>) -> Self {
        let deferred = deferred.into();
        match deferred.get_completed() {
            Some(Err(failure)) if !failure.is_cancellation() => Failed(failure),
            Some(Ok(value)) => Ready(value),
            _ => Pending(deferred),
        }
    }

    /// A ready value: `Sync` for `Ok`, `Failed` for `Err`.
    pub fn from_outcome(outcome: Outcome<T>) -> Self {
        outcome.map_or_else(Failed, Ready)
    }

    /// Transforms a successful value. A failure stays as it is, and `block` is not called.
    pub fn map<U: DeferredValue>(self, block: impl FnOnce(T) -> Outcome<U> + Send + 'static) -> Outcome<Value<U>> {
        Ok(match self {
            Ready(value) => Ready(block(value)?),
            Failed(failure) => Failed(failure),
            Pending(deferred) => Value::from_deferred(deferred.then_apply(block)),
        })
    }

    /// Like `map`, for a `block` that returns a value itself. The result is pending as long as either is.
    pub fn and_then<U: DeferredValue>(
        self,
        block: impl FnOnce(T) -> Outcome<Value<U>> + Send + 'static,
    ) -> Outcome<Value<U>> {
        match self {
            Ready(value) => block(value),
            Failed(failure) => Ok(Failed(failure)),
            Pending(deferred) => {
                let composed = deferred.then_compose(|value| block(value).map(|next| next.as_deferred()));
                Ok(Value::from_deferred(composed))
            }
        }
    }

    /// The value as a deferred. A ready value gives a completed one.
    pub fn as_deferred(&self) -> Deferred<T> {
        match self {
            Ready(value) => completed_deferred(value.clone()),
            Failed(failure) => exceptional_deferred(failure.clone()),
            Pending(deferred) => deferred.clone(),
        }
    }

    /// Waits for the value. Returns at once if it is ready.
    pub async fn wait(self) -> Outcome<T> {
        match self {
            Ready(value) => Ok(value),
            Failed(failure) => Err(failure),
            Pending(deferred) => deferred.await,
        }
    }

    /// Waits for the value and uses `block` instead if it is a failure.
    #[cfg(test)]
    pub(crate) async fn await_or_else(
        self,
        block: impl FnOnce(Throwable) -> Outcome<T> + Send + 'static,
    ) -> Outcome<T> {
        match self {
            Ready(value) => Ok(value),
            Failed(failure) => block(failure),
            Pending(deferred) => deferred.handle(|outcome| outcome.or_else(block)).await,
        }
    }

    /// Like `get_completed`, but moves a ready value out instead of copying it.
    pub fn into_completed(self) -> Outcome<T> {
        match self {
            Ready(value) => Ok(value),
            Failed(failure) => Err(failure),
            Pending(deferred) => deferred
                .take_completed()
                .unwrap_or_else(|| Err(IllegalStateException("This job has not completed yet".into()).into())),
        }
    }

    /// The result of a value that is ready. Fails with an `IllegalStateException` if it is still pending.
    pub fn get_completed(&self) -> Outcome<T> {
        match self {
            Ready(value) => Ok(value.clone()),
            Failed(failure) => Err(failure.clone()),
            Pending(deferred) => deferred
                .get_completed()
                .unwrap_or_else(|| Err(IllegalStateException("This job has not completed yet".into()).into())),
        }
    }

    /// Replaces a failure with the value that `block` returns. A successful value stays as it is.
    pub fn or_else(self, block: impl FnOnce(Throwable) -> Outcome<Value<T>> + Send + 'static) -> Outcome<Value<T>> {
        match self {
            Ready(value) => Ok(Ready(value)),
            Failed(failure) => block(failure),
            Pending(deferred) => {
                let composed = deferred.exceptionally_compose(|failure| block(failure).map(|next| next.as_deferred()));
                Ok(Value::from_deferred(composed))
            }
        }
    }

    /// Transforms the value or the failure. Unlike `map`, `block` also sees a failure and may turn it into a value.
    pub fn then_apply<U: DeferredValue>(
        self,
        block: impl FnOnce(Outcome<T>) -> Outcome<U> + Send + 'static,
    ) -> Outcome<Value<U>> {
        Ok(match self {
            Ready(value) => Ready(block(Ok(value))?),
            Failed(failure) => Ready(block(Err(failure))?),
            Pending(deferred) => Value::from_deferred(deferred.handle(block)),
        })
    }

    /// Like `then_apply`, for a `block` that returns a value itself.
    pub fn then<U: DeferredValue>(
        self,
        block: impl FnOnce(Outcome<T>) -> Outcome<Value<U>> + Send + 'static,
    ) -> Outcome<Value<U>> {
        match self {
            Ready(value) => block(Ok(value)),
            Failed(failure) => block(Err(failure)),
            Pending(deferred) => {
                let composed = deferred.handle(block).then_compose(|next| Ok(next.as_deferred()));
                Ok(Value::from_deferred(composed))
            }
        }
    }

    /// Runs `block` when the value is there: at once if it is ready, otherwise when the deferred completes.
    ///
    /// It is not run if the request is cancelled first, or if the failure is a cancellation of the caller's own
    /// control flow.
    pub fn on_completion(self, block: impl FnOnce(Outcome<T>) + Send + 'static) {
        let deferred = match self {
            Ready(value) => return block(Ok(value)),
            Failed(failure) => return block(Err(failure)),
            Pending(deferred) => deferred,
        };
        let caller = CompletionCaller::capture();
        let request_job = Job::current().filter(Job::is_active);
        deferred.invoke_on_completion(move |outcome| {
            let is_request_cancelled = request_job.as_ref().is_some_and(Job::is_cancelled);
            if !is_request_cancelled && caller.control_flow_cancellation(outcome.as_ref().err()).is_none() {
                block(outcome.clone());
            }
        });
    }

    /// Completes when all values do. A failure that is already there is returned at once, without waiting for
    /// the other values.
    pub fn wait_all(values: &[Value<T>]) -> Value<()> {
        Self::wait_all_of(values)
    }

    /// Like `wait_all`, for values that are not in one slice, so callers need not clone them.
    pub fn wait_all_of<'a>(values: impl IntoIterator<Item = &'a Value<T>>) -> Value<()>
    where
        T: 'a,
    {
        let mut pending: Vec<Arc<dyn AnyDeferred>> = Vec::new();
        for value in values {
            match value {
                Ready(_) => {}
                Failed(failure) => return Failed(failure.clone()),
                Pending(deferred) => pending.push(Arc::new(deferred.clone())),
            }
        }
        if pending.is_empty() {
            Ready(())
        } else {
            Value::from_deferred(wait_all_deferreds(pending))
        }
    }
}

/// Failures and deferreds are compared by identity.
impl<T: PartialEq> PartialEq for Value<T> {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Ready(a), Ready(b)) => a == b,
            (Failed(a), Failed(b)) => a == b,
            (Pending(a), Pending(b)) => a.same(b),
            _ => false,
        }
    }
}
impl<T: fmt::Debug> fmt::Debug for Value<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Ready(value) => f.debug_tuple("Ready").field(value).finish(),
            Failed(failure) => f.debug_tuple("Failed").field(failure).finish(),
            Pending(_) => f.write_str("Pending"),
        }
    }
}
