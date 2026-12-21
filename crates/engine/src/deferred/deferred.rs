//! What Viaduct uses of `kotlinx.coroutines.Deferred`. Not an upstream file.
//!
//! One outcome is shared by any number of readers, so values are cloned out. A cancelled
//! deferred is one that failed with a cancellation exception, as in kotlinx.coroutines.
use std::future::{Future, IntoFuture};
use std::ops::Deref;
use std::panic::{catch_unwind, resume_unwind, AssertUnwindSafe};
use std::pin::Pin;
use std::sync::{Arc, Mutex, MutexGuard};
use std::task::{Context, Poll, Waker};

use cortenql_errors::throwable::Throwable;

use crate::deferred::job::Job;

/// How a deferred ends: with a value or with a failure.
pub type Outcome<T> = Result<T, Throwable>;
/// Runs once with the outcome.
type Callback<T> = Box<dyn FnOnce(&Outcome<T>) + Send>;

/// The state that the clones of a [`Deferred`] share.
struct State<T> {
    /// `None` while pending. Set once.
    outcome: Option<Outcome<T>>,
    /// Called when the outcome is set, in the order of their registration.
    callbacks: Vec<Callback<T>>,
    /// The tasks that await the outcome.
    wakers: Vec<Waker>,
    /// The parent and this deferred's registration on it.
    parent: Option<(Job, u64)>,
}

/// A value that arrives later. Readers may also cancel it.
pub struct Deferred<T>(Arc<Mutex<State<T>>>);

impl<T> Clone for Deferred<T> {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}

impl<T> Deferred<T> {
    /// Locks the state. A poisoned lock is used anyway, because callbacks never run under it.
    fn state(&self) -> MutexGuard<'_, State<T>> {
        self.0.lock().unwrap_or_else(|e| e.into_inner())
    }
    /// Whether there is an outcome: a value, a failure or a cancellation.
    pub fn is_completed(&self) -> bool {
        self.state().outcome.is_some()
    }
    /// The failure, if this completed with one.
    pub fn failure(&self) -> Option<Throwable> {
        self.state().outcome.as_ref().and_then(|o| o.as_ref().err().cloned())
    }
    /// Whether this ended with a cancellation exception.
    pub fn is_cancelled(&self) -> bool {
        self.failure().is_some_and(|e| e.is_cancellation())
    }
    /// Whether both are the same deferred, as opposed to two with equal outcomes.
    pub fn same(&self, other: &Deferred<T>) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }
}

impl<T: Clone + Send + 'static> Deferred<T> {
    /// The outcome, or `None` while pending. Kotlin: `getCompleted()`.
    pub fn get_completed(&self) -> Option<Outcome<T>> {
        self.state().outcome.clone()
    }

    /// The outcome, moved out when nothing else holds this deferred, and copied otherwise.
    pub fn take_completed(self) -> Option<Outcome<T>> {
        match Arc::try_unwrap(self.0) {
            Ok(mutex) => mutex.into_inner().unwrap_or_else(|e| e.into_inner()).outcome,
            Err(shared) => Deferred(shared).get_completed(),
        }
    }

    /// Ends this with `cause`, which should be a cancellation exception. Returns whether this call ended it.
    /// Has no effect once completed.
    pub fn cancel(&self, cause: Throwable) -> bool {
        self.settle(Err(cause))
    }

    /// Runs `callback` with the outcome, immediately if there already is one. Otherwise it
    /// runs on the completing thread.
    pub fn invoke_on_completion(&self, callback: impl FnOnce(&Outcome<T>) + Send + 'static) {
        let outcome = {
            let mut state = self.state();
            match &state.outcome {
                Some(outcome) => outcome.clone(),
                None => {
                    state.callbacks.push(Box::new(callback));
                    return;
                }
            }
        };
        callback(&outcome);
    }

    /// Sets the outcome if there is none yet. Then removes the registration on the parent, wakes the
    /// readers and runs the callbacks. Returns whether this call set the outcome.
    fn settle(&self, outcome: Outcome<T>) -> bool {
        let (callbacks, wakers, parent) = {
            let mut state = self.state();
            if state.outcome.is_some() {
                return false;
            }
            state.outcome = Some(outcome.clone());
            let callbacks = std::mem::take(&mut state.callbacks);
            (callbacks, std::mem::take(&mut state.wakers), state.parent.take())
        };
        if let Some((parent, id)) = parent {
            parent.remove_handler(id);
        }
        wakers.into_iter().for_each(Waker::wake);
        // Every callback runs even if an earlier one panics, or its waiters would hang.
        let mut panic = None;
        for callback in callbacks {
            let result = catch_unwind(AssertUnwindSafe(|| callback(&outcome)));
            panic = panic.or(result.err());
        }
        if let Some(payload) = panic {
            resume_unwind(payload);
        }
        true
    }
}

/// The producing side of a [`Deferred`].
pub struct CompletableDeferred<T>(Deferred<T>);

impl<T> Clone for CompletableDeferred<T> {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}
impl<T> Deref for CompletableDeferred<T> {
    type Target = Deferred<T>;
    fn deref(&self) -> &Deferred<T> {
        &self.0
    }
}
impl<T> From<CompletableDeferred<T>> for Deferred<T> {
    fn from(value: CompletableDeferred<T>) -> Self {
        value.0
    }
}

impl<T: Clone + Send + 'static> CompletableDeferred<T> {
    /// A pending deferred.
    /// Cancelled along with `parent`, or right away if the parent already is cancelled.
    pub fn new(parent: Option<&Job>) -> Self {
        let deferred = Deferred(Arc::new(Mutex::new(State {
            outcome: None,
            callbacks: Vec::new(),
            wakers: Vec::new(),
            parent: None,
        })));
        if let Some(parent) = parent {
            let child = Arc::downgrade(&deferred.0);
            let id = parent.on_cancel(move |cause| {
                if let Some(child) = child.upgrade() {
                    Deferred(child).cancel(cause.clone());
                }
            });
            if let Some(id) = id {
                let mut state = deferred.state();
                if state.outcome.is_none() {
                    state.parent = Some((parent.clone(), id));
                }
            }
        }
        Self(deferred)
    }

    /// Returns whether this call completed it.
    pub fn complete(&self, value: T) -> bool {
        self.settle(Ok(value))
    }
    /// Fails it. Returns whether this call completed it.
    pub fn complete_exceptionally(&self, failure: Throwable) -> bool {
        self.settle(Err(failure))
    }
    /// Completes it with a value or a failure. Returns whether this call completed it.
    pub fn complete_with(&self, outcome: Outcome<T>) -> bool {
        self.settle(outcome)
    }
    /// Replaces the outcome, or sets it, so that this no longer refers to the value.
    pub fn forget(&self, failure: Throwable) {
        if !self.settle(Err(failure.clone())) {
            let outcome = self.state().outcome.replace(Err(failure));
            drop(outcome);
        }
    }
    /// The reading side.
    pub fn deferred(&self) -> Deferred<T> {
        self.0.clone()
    }
}

/// The future of [`Deferred`]. Dropping it only stops this reader.
pub struct Await<T>(Deferred<T>);
impl<T: Clone> Future for Await<T> {
    type Output = Outcome<T>;
    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Outcome<T>> {
        let mut state = self.0.state();
        if let Some(outcome) = &state.outcome {
            return Poll::Ready(outcome.clone());
        }
        if !state.wakers.iter().any(|w| w.will_wake(cx.waker())) {
            state.wakers.push(cx.waker().clone());
        }
        Poll::Pending
    }
}
impl<T: Clone> IntoFuture for Deferred<T> {
    type Output = Outcome<T>;
    type IntoFuture = Await<T>;
    fn into_future(self) -> Await<T> {
        Await(self)
    }
}
impl<T: Clone> IntoFuture for &Deferred<T> {
    type Output = Outcome<T>;
    type IntoFuture = Await<T>;
    fn into_future(self) -> Await<T> {
        Await(self.clone())
    }
}

/// A [`Deferred`] of any type, for code that only needs to know when it ends.
pub trait AnyDeferred: Send + Sync {
    /// Whether it has ended, in any way.
    fn is_completed(&self) -> bool;
    /// The failure, if it ended with one.
    fn failure(&self) -> Option<Throwable>;
    /// Cancels it. Has no effect once it has ended.
    fn cancel(&self, cause: Throwable);
    /// The callback gets the failure, if any.
    fn on_end(&self, callback: Box<dyn FnOnce(Option<&Throwable>) + Send>);
}
impl<T: Clone + Send + 'static> AnyDeferred for Deferred<T> {
    fn is_completed(&self) -> bool {
        Deferred::is_completed(self)
    }
    fn failure(&self) -> Option<Throwable> {
        Deferred::failure(self)
    }
    fn cancel(&self, cause: Throwable) {
        Deferred::cancel(self, cause);
    }
    fn on_end(&self, callback: Box<dyn FnOnce(Option<&Throwable>) + Send>) {
        self.invoke_on_completion(move |outcome| callback(outcome.as_ref().err()));
    }
}
