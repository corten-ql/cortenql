//! Remembers the values of a field while a query runs.
//!
//! The result store of an object (`execution::object_engine_result`) keeps one [`Cell`] per field. Whoever claims
//! the cell first resolves the field; everybody else reads its slots as [`Value`]s and waits if needed.
use std::fmt;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use cortenql_errors::throwable::{CortenQLException, Throwable};
use tokio::sync::SetOnce;

use crate::runtime::value::{Outcome, Value};

/// The slot for the value that was fetched.
pub const RAW_VALUE_SLOT: usize = 0;
/// The slot for the result of the access check.
pub const ACCESS_CHECK_SLOT: usize = 1;
/// The values of both slots: the raw value, and the access check.
type Slots<T> = [Value<T>; 2];

/// The raw value of a field and its access check. The first writer sets both, and later writers do nothing. The
/// slots can be read before they are written, and the reader then waits for that.
///
/// Clones share the same slots.
pub struct Cell<T>(Arc<State<T>>);

/// The shared state of a cell.
struct State<T> {
    /// Whether a writer has taken the cell. It is set before the writer's block runs and never reset.
    is_claimed: AtomicBool,
    slots: SetOnce<Slots<T>>,
}

impl<T> Clone for Cell<T> {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}
impl<T> Default for Cell<T> {
    fn default() -> Self {
        Self(Arc::new(State { is_claimed: AtomicBool::new(false), slots: SetOnce::new() }))
    }
}
/// A cell that is already written.
impl<T> From<Slots<T>> for Cell<T> {
    fn from(slots: Slots<T>) -> Self {
        Self(Arc::new(State { is_claimed: AtomicBool::new(true), slots: SetOnce::from(slots) }))
    }
}

impl<T: Clone + Send + Sync + 'static> Cell<T> {
    /// Waits for the value in a slot. Fails with the failure it was set to.
    pub async fn fetch(&self, slot: usize) -> Outcome<T> {
        self.0.slots.wait().await[slot].clone().wait().await
    }

    /// The value in a slot, without waiting. If the cell is not written yet, the value is pending until it is.
    pub fn get_value(&self, slot: usize) -> Value<T> {
        match self.0.slots.get() {
            Some(slots) => slots[slot].clone(),
            None => {
                let cell = self.clone();
                Value::pending(async move { cell.fetch(slot).await })
            }
        }
    }

    /// Writes what `block` returns, unless the cell has been claimed before. If `block` fails, the failure is
    /// returned, and both slots become a [`CellComputeException`]. They do so too if it panics.
    pub fn compute_if_absent(&self, block: impl FnOnce() -> Outcome<Slots<T>>) -> Outcome<()> {
        if self.0.is_claimed.swap(true, Ordering::AcqRel) {
            return Ok(());
        }
        // Without this, readers would wait forever if `block` panics.
        let fail_on_panic = FailOnDrop(self);
        let result = block();
        std::mem::forget(fail_on_panic);
        match result {
            Ok(slots) => {
                self.write(slots);
                Ok(())
            }
            Err(failure) => {
                self.fail(failure.clone());
                Err(failure)
            }
        }
    }

    /// Sets the slots. Only the one who claimed the cell does this, and only once.
    fn write(&self, slots: Slots<T>) {
        assert!(self.0.slots.set(slots).is_ok(), "a cell is written once");
    }
    /// Sets both slots to a [`CellComputeException`] with this cause.
    fn fail(&self, cause: Throwable) {
        let failure = Throwable::new(CellComputeException(cause));
        self.write([Value::Failed(failure.clone()), Value::Failed(failure)]);
    }
}

/// Fails the cell when dropped, which happens only if the writer's block panics.
struct FailOnDrop<'a, T: Clone + Send + Sync + 'static>(&'a Cell<T>);
impl<T: Clone + Send + Sync + 'static> Drop for FailOnDrop<'_, T> {
    fn drop(&mut self) {
        self.0.fail(Throwable::message("The block panicked"));
    }
}

/// What readers of a cell get if it could not be written. The failure of the writer is its cause.
#[derive(Debug, Clone)]
pub struct CellComputeException(Throwable);
impl fmt::Display for CellComputeException {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Cell.compute block failed")
    }
}
impl std::error::Error for CellComputeException {}
impl CortenQLException for CellComputeException {
    fn throwable_cause(&self) -> Option<&Throwable> {
        Some(&self.0)
    }
}
