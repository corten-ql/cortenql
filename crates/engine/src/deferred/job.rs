//! What Viaduct uses of `kotlinx.coroutines.Job`: a cancellable owner of pending work. Not an
//! upstream file.
use std::fmt;
use std::sync::{Arc, Mutex, MutexGuard};

use cortenql_errors::throwable::Throwable;

/// Called with the cause when the job is cancelled.
type Handler = Box<dyn FnOnce(&Throwable) + Send>;

/// The life of a job. Only an active job changes its phase.
enum Phase {
    /// Accepts work.
    Active,
    /// Cancelled with this cause.
    Cancelled(Throwable),
}
/// The state that the clones of a [`Job`] share.
struct State {
    /// Where the job is in its life.
    phase: Phase,
    /// What to cancel along with the job, in the order of registration.
    handlers: Vec<Handler>,
}

/// A supervisor job. Cancelling it cancels its children, but a failed or cancelled child
/// affects neither the job nor its siblings. Clones are the same job.
#[derive(Clone)]
pub struct Job(Arc<Mutex<State>>);

impl Job {
    /// A root job, or a child that is cancelled along with `parent`.
    pub fn supervisor(parent: Option<&Job>) -> Self {
        let job = Self(Arc::new(Mutex::new(State { phase: Phase::Active, handlers: Vec::new() })));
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

    /// Locks the state.
    fn state(&self) -> MutexGuard<'_, State> {
        // Handlers never run under the lock, so a poisoned state is still consistent.
        self.0.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Whether the job was not cancelled.
    pub fn is_active(&self) -> bool {
        matches!(self.state().phase, Phase::Active)
    }
    /// Whether the job was cancelled.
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
        for handler in handlers {
            handler(&cause);
        }
    }

    /// Runs `handler` once if the job is cancelled, immediately if it already is.
    pub fn on_cancel(&self, handler: impl FnOnce(&Throwable) + Send + 'static) {
        let mut state = self.state();
        let cause = match &state.phase {
            Phase::Active => {
                state.handlers.push(Box::new(handler));
                return;
            }
            Phase::Cancelled(cause) => cause.clone(),
        };
        drop(state);
        handler(&cause);
    }
}

impl fmt::Debug for Job {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let phase = match self.state().phase {
            Phase::Active => "Active",
            Phase::Cancelled(_) => "Cancelled",
        };
        write!(f, "Job({phase})")
    }
}
