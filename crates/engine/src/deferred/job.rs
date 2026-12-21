//! What Viaduct uses of `kotlinx.coroutines.Job`: a cancellable owner of pending work. Not an
//! upstream file.
use std::collections::BTreeMap;
use std::fmt;
use std::future::Future;
use std::sync::{Arc, Mutex, MutexGuard};

use cortenql_errors::throwable::{CancellationException, Throwable};
use tokio::task::futures::TaskLocalFuture;

tokio::task_local! {
    /// The job of the request that the running code belongs to.
    static CURRENT: Job;
}

/// Called with the cause when the job is cancelled.
type Handler = Box<dyn FnOnce(&Throwable) + Send>;

/// The life of a job. Only an active job changes its phase.
enum Phase {
    /// Accepts work.
    Active,
    /// Ended normally.
    Completed,
    /// Cancelled with this cause.
    Cancelled(Throwable),
}
/// The state that the clones of a [`Job`] share.
struct State {
    /// Where the job is in its life.
    phase: Phase,
    /// The id of the next handler.
    next_id: u64,
    /// What to cancel along with the job, by registration id. Handlers run in the order of registration.
    handlers: BTreeMap<u64, Handler>,
}

/// A supervisor job. Cancelling it cancels its children, but a failed or cancelled child
/// affects neither the job nor its siblings. Clones are the same job.
#[derive(Clone)]
pub struct Job(Arc<Mutex<State>>);

impl Job {
    /// A root job, or a child that is cancelled along with `parent`.
    pub fn supervisor(parent: Option<&Job>) -> Self {
        let job = Self(Arc::new(Mutex::new(State { phase: Phase::Active, next_id: 0, handlers: BTreeMap::new() })));
        if let Some(parent) = parent {
            let child = Arc::downgrade(&job.0);
            parent.on_cancel(move |cause| {
                if let Some(child) = child.upgrade() {
                    Job(child).cancel(cause.clone());
                }
            });
        }
        job
    }

    /// The job of the request that the calling code belongs to, if there is one.
    pub fn current() -> Option<Self> {
        CURRENT.try_with(Clone::clone).ok()
    }

    /// Makes this the current job while `block` runs.
    pub fn run<R>(&self, block: impl FnOnce() -> R) -> R {
        CURRENT.sync_scope(self.clone(), block)
    }

    /// Makes this the current job while `future` runs, on whichever thread polls it.
    pub fn scope<F: Future>(self, future: F) -> TaskLocalFuture<Self, F> {
        CURRENT.scope(self, future)
    }

    /// Locks the state.
    fn state(&self) -> MutexGuard<'_, State> {
        // Handlers never run under the lock, so a poisoned state is still consistent.
        self.0.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Whether the job is neither completed nor cancelled.
    pub fn is_active(&self) -> bool {
        matches!(self.state().phase, Phase::Active)
    }
    /// Whether the job was cancelled. A job that completed normally was not.
    pub fn is_cancelled(&self) -> bool {
        matches!(self.state().phase, Phase::Cancelled(_))
    }
    /// The cause, if the job was cancelled.
    pub fn cancellation(&self) -> Option<Throwable> {
        match &self.state().phase {
            Phase::Cancelled(cause) => Some(cause.clone()),
            _ => None,
        }
    }

    /// Cancels the job and everything registered on it. Later calls have no effect.
    pub fn cancel(&self, cause: Throwable) {
        let handlers = {
            let mut state = self.state();
            if !matches!(state.phase, Phase::Active) {
                return;
            }
            state.phase = Phase::Cancelled(cause.clone());
            std::mem::take(&mut state.handlers)
        };
        for handler in handlers.into_values() {
            handler(&cause);
        }
    }

    /// Ends the job normally. Work still registered on it is released, not cancelled.
    pub fn complete(&self) {
        let released = {
            let mut state = self.state();
            if matches!(state.phase, Phase::Active) {
                state.phase = Phase::Completed;
            }
            std::mem::take(&mut state.handlers)
        };
        drop(released);
    }

    /// Runs `handler` once if the job is cancelled, immediately if it already is.
    /// Returns an id for [`Job::remove_handler`].
    pub fn on_cancel(&self, handler: impl FnOnce(&Throwable) + Send + 'static) -> Option<u64> {
        let mut state = self.state();
        let cause = match &state.phase {
            Phase::Active => {
                let id = state.next_id;
                state.next_id += 1;
                state.handlers.insert(id, Box::new(handler));
                return Some(id);
            }
            Phase::Completed => return None,
            Phase::Cancelled(cause) => cause.clone(),
        };
        drop(state);
        handler(&cause);
        None
    }

    /// Removes a handler registered with [`Job::on_cancel`] without running it. Does nothing if it is gone.
    pub fn remove_handler(&self, id: u64) {
        let removed = self.state().handlers.remove(&id);
        drop(removed);
    }

    /// The number of pending registrations, including child jobs.
    #[cfg(test)]
    pub(crate) fn child_count(&self) -> usize {
        self.state().handlers.len()
    }

    /// Referential equality, Kotlin's `===`.
    pub fn same(&self, other: &Job) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }
}

impl fmt::Debug for Job {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let phase = match self.state().phase {
            Phase::Active => "Active",
            Phase::Completed => "Completed",
            Phase::Cancelled(_) => "Cancelled",
        };
        write!(f, "Job({phase})")
    }
}

/// Kotlin: `job.cancel()` without a cause.
pub fn cancellation(message: &str) -> Throwable {
    CancellationException::new(message).into()
}
