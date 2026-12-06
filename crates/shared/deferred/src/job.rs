//! What Viaduct uses of `kotlinx.coroutines.Job`: a cancellable owner of pending work. Not an
//! upstream file.
use std::collections::BTreeMap;
use std::fmt;
use std::sync::{Arc, Mutex, MutexGuard};

use vd_shared_errors::throwable::{CancellationException, Throwable};

type Handler = Box<dyn FnOnce(&Throwable) + Send>;

enum Phase {
    Active,
    Completed,
    Cancelled(Throwable),
}
struct State {
    phase: Phase,
    next_id: u64,
    handlers: BTreeMap<u64, Handler>,
}

/// A supervisor job. Cancelling it cancels its children, but a failed or cancelled child
/// affects neither the job nor its siblings. Clones are the same job.
#[derive(Clone)]
pub struct Job(Arc<Mutex<State>>);

impl Job {
    /// A root job, or a child that is cancelled along with `parent`.
    pub fn supervisor(parent: Option<&Job>) -> Self {
        let job = Self(Arc::new(Mutex::new(State {
            phase: Phase::Active,
            next_id: 0,
            handlers: BTreeMap::new(),
        })));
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

    fn state(&self) -> MutexGuard<'_, State> {
        // Handlers never run under the lock, so a poisoned state is still consistent.
        self.0.lock().unwrap_or_else(|e| e.into_inner())
    }

    pub fn is_active(&self) -> bool {
        matches!(self.state().phase, Phase::Active)
    }
    pub fn is_cancelled(&self) -> bool {
        matches!(self.state().phase, Phase::Cancelled(_))
    }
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
