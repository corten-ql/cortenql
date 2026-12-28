//! A value that may already be there, may come later, or may be a failure.
//!
//! Execution uses [`Value`] for the results of fields, so that work that is already done does not pay for a
//! future. Only a value that is really pending has one.
//!
//! A pending value is an ordinary Rust future: **it makes progress only while something waits for it.** Work
//! that has to go on by itself is started in the `RequestScope` of the request.
use std::fmt;
use std::future::Future;

use cortenql_errors::exceptions::InternalError;
use cortenql_errors::throwable::{CancellationException, Kind, Throwable};
use futures_util::future::{BoxFuture, FutureExt, Shared};
use futures_util::stream::{FuturesUnordered, StreamExt};

/// The result of a step of the execution.
pub type Outcome<T> = Result<T, Throwable>;

/// The failure of work that was cancelled.
pub fn cancellation(message: &str) -> Throwable {
    CancellationException::new(message).into()
}

/// A result that is ready, failed or pending.
///
/// The callbacks return an [`Outcome`] because they may fail. For a value that is ready the callback runs at
/// once, and its failure is returned to the caller as `Err`. For a pending value it runs when something waits
/// for the new value, and the failure ends up in that.
#[derive(Clone)]
pub enum Value<T> {
    /// Ready, with success.
    Ready(T),
    /// Ready, with a failure.
    Failed(Throwable),
    /// Pending when it was created. Clones share the work and its result.
    Pending(Shared<BoxFuture<'static, Outcome<T>>>),
}
use Value::{Failed, Pending, Ready};

impl<T: Clone + Send + Sync + 'static> Value<T> {
    /// The result of a future, which runs while something waits for the value.
    pub fn pending(future: impl Future<Output = Outcome<T>> + Send + 'static) -> Self {
        Pending(future.boxed().shared())
    }

    /// A ready value: `Ready` for `Ok`, `Failed` for `Err`.
    pub fn from_outcome(outcome: Outcome<T>) -> Self {
        outcome.map_or_else(Failed, Ready)
    }

    /// The same value, but pending until something waits for it. Callbacks on it do not run before that.
    pub fn when_asked(self) -> Self {
        Self::pending(self.wait())
    }

    /// The same value, but ready if the work of a pending one is done.
    fn settled(self) -> Self {
        match &self {
            Pending(future) => future.peek().cloned().map_or(self, Self::from_outcome),
            _ => self,
        }
    }

    /// Transforms a successful value. A failure stays as it is, and `block` is not called.
    pub fn map<U: Clone + Send + Sync + 'static>(
        self,
        block: impl FnOnce(T) -> Outcome<U> + Send + 'static,
    ) -> Outcome<Value<U>> {
        self.and_then(|value| block(value).map(Ready))
    }

    /// Like `map`, for a `block` that returns a value itself. The result is pending as long as either is.
    pub fn and_then<U: Clone + Send + Sync + 'static>(
        self,
        block: impl FnOnce(T) -> Outcome<Value<U>> + Send + 'static,
    ) -> Outcome<Value<U>> {
        match self.settled() {
            Ready(value) => block(value),
            Failed(failure) => Ok(Failed(failure)),
            Pending(future) => Ok(Value::pending(async move { block(future.await?)?.wait().await })),
        }
    }

    /// Replaces a failure with the value that `block` returns. A successful value stays as it is, and so does
    /// a cancellation: there is nothing to go on for.
    pub fn or_else(self, block: impl FnOnce(Throwable) -> Outcome<Value<T>> + Send + 'static) -> Outcome<Value<T>> {
        self.then(|outcome| match outcome {
            Err(failure) if failure.kind() != Kind::Cancelled => block(failure),
            outcome => Ok(Value::from_outcome(outcome)),
        })
    }

    /// Continues with the value or the failure. Unlike `and_then`, `block` also sees a failure.
    pub fn then<U: Clone + Send + Sync + 'static>(
        self,
        block: impl FnOnce(Outcome<T>) -> Outcome<Value<U>> + Send + 'static,
    ) -> Outcome<Value<U>> {
        match self.settled() {
            Ready(value) => block(Ok(value)),
            Failed(failure) => block(Err(failure)),
            Pending(future) => Ok(Value::pending(async move { block(future.await)?.wait().await })),
        }
    }

    /// Waits for the value. Returns at once if it is ready.
    pub async fn wait(self) -> Outcome<T> {
        match self {
            Ready(value) => Ok(value),
            Failed(failure) => Err(failure),
            Pending(future) => future.await,
        }
    }

    /// The result of a value that is ready. Fails with an `InternalError` if it is still pending.
    pub fn get_completed(&self) -> Outcome<T> {
        self.clone().into_completed()
    }
    /// Like `get_completed`, for a value that is not needed any more.
    pub fn into_completed(self) -> Outcome<T> {
        match self.settled() {
            Ready(value) => Ok(value),
            Failed(failure) => Err(failure),
            Pending(_) => Err(InternalError::new("The value is still pending").into()),
        }
    }

    /// Completes when all values do, with the first failure. A failure that is already there is returned at
    /// once, without waiting for the other values. A value that is ready is not copied.
    pub fn wait_all<'a>(values: impl IntoIterator<Item = &'a Value<T>>) -> Value<()> {
        let mut pending = Vec::new();
        for value in values {
            match value {
                Ready(_) => {}
                Failed(failure) => return Failed(failure.clone()),
                Pending(future) => match future.peek() {
                    Some(Ok(_)) => {}
                    Some(Err(failure)) => return Failed(failure.clone()),
                    None => pending.push(future.clone()),
                },
            }
        }
        if pending.is_empty() {
            return Ready(());
        }
        Value::pending(async move {
            let mut pending = FuturesUnordered::from_iter(pending);
            let mut all = Ok(());
            while let Some(outcome) = pending.next().await {
                all = all.and(outcome.map(drop));
            }
            all
        })
    }
}

/// Failures and pending values are compared by identity.
impl<T: PartialEq> PartialEq for Value<T> {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Ready(a), Ready(b)) => a == b,
            (Failed(a), Failed(b)) => a == b,
            (Pending(a), Pending(b)) => a.ptr_eq(b),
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
