//! Finds loads that wait for each other.
//!
//! A resolver can load something itself, and wait for it. If that waits for the first load again, neither would ever
//! finish. So a load for a resolver says so before it waits, and fails if it would close such a circle.
use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

/// One call of a batch loader in a request.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct CallId(u64);

/// Something that a call can wait for.
pub(super) trait Pending: Send + Sync {
    /// The call that is working on it. `None` before it starts and after it is done.
    fn running(&self) -> Option<CallId>;
}

/// What the calls of a request wait for.
#[derive(Default)]
pub struct Waits {
    last_call: AtomicU64,
    /// Each entry is there as long as a [`Waiting`].
    by_call: Mutex<HashMap<CallId, Vec<Arc<dyn Pending>>>>,
}

/// A call that waits. It stops to do so when this is dropped.
pub(super) struct Waiting<'a> {
    waits: &'a Waits,
    call: CallId,
    target: Arc<dyn Pending>,
}

impl Waits {
    /// The ID for a new call.
    pub(super) fn new_call(&self) -> CallId {
        CallId(self.last_call.fetch_add(1, Ordering::Relaxed))
    }

    /// Notes that `call` waits for `target`. `None` if `target` waits for `call`, directly or through others.
    pub(super) fn wait(&self, call: CallId, target: Arc<dyn Pending>) -> Option<Waiting<'_>> {
        // The lock is held for both steps, so that two calls cannot close a circle at the same time.
        let mut by_call = self.lock();
        let (mut open, mut seen) = (Vec::from_iter(target.running()), HashSet::new());
        while let Some(next) = open.pop() {
            if next == call {
                return None;
            }
            if seen.insert(next) {
                open.extend(by_call.get(&next).into_iter().flatten().filter_map(|target| target.running()));
            }
        }
        by_call.entry(call).or_default().push(target.clone());
        Some(Waiting { waits: self, call, target })
    }

    fn lock(&self) -> MutexGuard<'_, HashMap<CallId, Vec<Arc<dyn Pending>>>> {
        self.by_call.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl Drop for Waiting<'_> {
    fn drop(&mut self) {
        let mut by_call = self.waits.lock();
        if let Some(targets) = by_call.get_mut(&self.call) {
            if let Some(at) = targets.iter().position(|target| Arc::ptr_eq(target, &self.target)) {
                targets.swap_remove(at);
            }
            if targets.is_empty() {
                by_call.remove(&self.call);
            }
        }
    }
}
