//! Remembers the values of a field while a query runs.
//!
//! The result store of an object (`execution::object_engine_result`) keeps one [`Cell`] per field. Whoever claims
//! the cell first resolves the field; everybody else reads its slots as [`Value`]s and waits if needed.
use std::fmt;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use cortenql_errors::error::{Error, Kind};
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
pub struct Cell<T> {
    state: Arc<State<T>>,
}

/// The shared state of a cell.
struct State<T> {
    /// Whether a writer has taken the cell. It is set before the writer's block runs and never reset.
    is_claimed: AtomicBool,
    /// On its own, because the check waits for it. If the check held the whole cell, that would never be freed.
    raw: Arc<SetOnce<Value<T>>>,
    check: SetOnce<Value<T>>,
}

impl<T> Clone for Cell<T> {
    fn clone(&self) -> Self {
        Self { state: self.state.clone() }
    }
}
impl<T> Default for Cell<T> {
    fn default() -> Self {
        Self {
            state: Arc::new(State {
                is_claimed: AtomicBool::new(false),
                raw: Arc::new(SetOnce::new()),
                check: SetOnce::new(),
            }),
        }
    }
}
/// A cell that is already written.
impl<T> From<Slots<T>> for Cell<T> {
    fn from([raw, check]: Slots<T>) -> Self {
        Self {
            state: Arc::new(State {
                is_claimed: AtomicBool::new(true),
                raw: Arc::new(raw.into()),
                check: check.into(),
            }),
        }
    }
}

impl<T: Clone + Send + Sync + 'static> Cell<T> {
    fn slot(&self, slot: usize) -> &SetOnce<Value<T>> {
        if slot == RAW_VALUE_SLOT {
            &self.state.raw
        } else {
            &self.state.check
        }
    }

    /// Waits for the value in a slot. Fails with the failure it was set to.
    pub async fn fetch(&self, slot: usize) -> Outcome<T> {
        self.slot(slot).wait().await.clone().wait().await
    }

    /// The value in a slot, without waiting. If the cell is not written yet, the value is pending until it is.
    pub fn get_value(&self, slot: usize) -> Value<T> {
        match self.slot(slot).get() {
            Some(value) => value.clone(),
            None if slot == RAW_VALUE_SLOT => {
                let raw = self.state.raw.clone();
                Value::pending(async move { raw.wait().await.clone().wait().await })
            }
            None => {
                let cell = self.clone();
                Value::pending(async move { cell.fetch(slot).await })
            }
        }
    }

    /// Writes what `block` returns, unless the cell has been claimed before. If `block` fails, the failure is
    /// returned, and both slots become a [`CellComputeError`]. They do so too if it panics.
    pub fn compute_if_absent(&self, block: impl FnOnce() -> Outcome<Slots<T>>) -> Outcome<()> {
        let write = || {
            let [raw, check] = block()?;
            self.set(RAW_VALUE_SLOT, raw);
            self.set(ACCESS_CHECK_SLOT, check);
            Ok(())
        };
        self.claim(write).map(drop)
    }

    /// Calls `block`, unless the cell has been claimed before, and returns whether it did. The block has to
    /// [`set`](Self::set) the slots, or to see to it that somebody will. If it fails or panics, both slots fail.
    pub fn claim(&self, block: impl FnOnce() -> Outcome<()>) -> Outcome<bool> {
        if self.state.is_claimed.swap(true, Ordering::AcqRel) {
            return Ok(false);
        }
        // Without this, readers would wait forever if `block` panics.
        let fail_on_panic = FailOnDrop { cell: self };
        let result = block();
        std::mem::forget(fail_on_panic);
        match result {
            Ok(()) => Ok(true),
            Err(failure) => {
                self.fail(failure.clone());
                Err(failure)
            }
        }
    }

    /// Sets a slot. Only the one who claimed the cell does this. A slot that is set stays as it is.
    pub fn set(&self, slot: usize, value: Value<T>) {
        let _ = self.slot(slot).set(value);
    }
    /// Sets both slots to a [`CellComputeError`] with this cause.
    fn fail(&self, cause: Error) {
        let failure = Error::from(CellComputeError { cause });
        self.set(RAW_VALUE_SLOT, Value::Failed(failure.clone()));
        self.set(ACCESS_CHECK_SLOT, Value::Failed(failure));
    }
}

/// Fails the cell when dropped, which happens only if the writer's block panics.
struct FailOnDrop<'a, T: Clone + Send + Sync + 'static> {
    cell: &'a Cell<T>,
}
impl<T: Clone + Send + Sync + 'static> Drop for FailOnDrop<'_, T> {
    fn drop(&mut self) {
        self.cell.fail(Error::message("The block panicked"));
    }
}

/// What readers of a cell get if it could not be written. The failure of the writer is its cause.
#[derive(Debug, Clone)]
pub struct CellComputeError {
    cause: Error,
}
impl fmt::Display for CellComputeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Cell.compute block failed")
    }
}
impl From<CellComputeError> for Error {
    fn from(error: CellComputeError) -> Self {
        let cause = error.cause.clone();
        Self::of_kind(Kind::Resolver, error, cause)
    }
}
