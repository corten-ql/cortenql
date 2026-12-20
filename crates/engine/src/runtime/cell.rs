//! Remembers the values of a field while a query runs.
//!
//! A [`Cell`] is a group of write-once slots. The result store of an object (`execution::object_engine_result`)
//! keeps one cell per field, with a slot for the raw value and one for the result of the access check. Whoever
//! claims the cell first resolves the field; everybody else reads the slots as [`Value`]s and waits if needed.
use std::fmt;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use cortenql_errors::throwable::{CortenQLException, IllegalArgumentException, IllegalStateException, Throwable};

use crate::deferred::deferred::{CompletableDeferred, Outcome};
use crate::deferred::deferred_extensions::Value as DeferredValue;
use crate::runtime::value::Value;

/// The largest number of slots that a [`Cell`] can have.
pub const MAX_SLOTS: usize = 32;

/// One or more slots that each hold a [`Value`]. The first writer sets all of them, and later writers
/// do nothing. A slot can be read before it is written, and the reader then waits for it.
///
/// Clones share the same slots.
pub struct Cell<T>(Arc<Mutex<State<T>>>);

/// The shared state of a cell.
struct State<T> {
    /// Whether a writer has taken the cell. It is set before the writer's block runs and never reset.
    claimed: bool,
    /// One entry per slot.
    slots: Vec<Slot<T>>,
}

/// One slot of a cell.
enum Slot<T> {
    /// Neither written nor read yet.
    Empty,
    /// Read before it was written.
    Awaited(CompletableDeferred<Value<T>>),
    /// Written. It does not change any more.
    Set(Value<T>),
}

impl<T> Clone for Cell<T> {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}

impl<T: DeferredValue> Cell<T> {
    /// An unclaimed cell with empty slots. Fails with an `IllegalArgumentException` unless `slot_count` is
    /// between 1 and [`MAX_SLOTS`].
    pub fn new(slot_count: usize) -> Outcome<Self> {
        if !(1..=MAX_SLOTS).contains(&slot_count) {
            return Err(IllegalArgumentException(format!("Cells must have 1 - {MAX_SLOTS} slots.")).into());
        }
        let slots = std::iter::repeat_with(|| Slot::Empty).take(slot_count).collect();
        Ok(Self(Arc::new(Mutex::new(State { claimed: false, slots }))))
    }

    /// A cell whose slots are set by `block` right away. Fails if `slot_count` is invalid or `block` fails.
    pub fn with_values(slot_count: usize, block: impl FnOnce(&mut SlotSetter<T>) -> Outcome<()>) -> Outcome<Self> {
        let cell = Self::new(slot_count)?;
        cell.compute_if_unclaimed("Newly created cell should be unclaimed", block)?;
        Ok(cell)
    }

    /// Waits for the value in a slot. Fails if the slot does not exist, or with the failure it was set to.
    pub async fn fetch(&self, slot: usize) -> Outcome<T> {
        self.get_value(slot)?.wait().await
    }

    /// The value in a slot, without waiting. If the slot is not written yet, the value is asynchronous and
    /// completes when the slot is written. Fails with an `IndexOutOfBoundsException` if the slot does not exist.
    pub fn get_value(&self, slot: usize) -> Outcome<Value<T>> {
        let awaited = {
            let mut state = self.lock();
            check_bounds(slot, state.slots.len())?;
            match &state.slots[slot] {
                Slot::Set(value) => return Ok(value.clone()),
                Slot::Awaited(deferred) => deferred.clone(),
                Slot::Empty => {
                    let deferred = CompletableDeferred::new(None);
                    state.slots[slot] = Slot::Awaited(deferred.clone());
                    deferred
                }
            }
        };
        Value::from_deferred(awaited).flat_map(Ok)
    }

    /// Lets `block` set every slot, unless the cell has been claimed before. If `block` fails, or does
    /// not set every slot exactly once, the failure is returned and every slot becomes a failure.
    pub fn compute_if_absent(&self, block: impl FnOnce(&mut SlotSetter<T>) -> Outcome<()>) -> Outcome<&Self> {
        self.compute(block)?;
        Ok(self)
    }

    /// Like [`compute_if_absent`](Self::compute_if_absent), but fails if the cell has been claimed.
    pub(crate) fn compute_if_unclaimed(
        &self,
        message: &str,
        block: impl FnOnce(&mut SlotSetter<T>) -> Outcome<()>,
    ) -> Outcome<&Self> {
        if !self.compute(block)? {
            return Err(IllegalStateException(message.to_owned()).into());
        }
        Ok(self)
    }

    /// Claims the cell and runs `block`, unless it is claimed already. Returns whether the cell was claimed here.
    ///
    /// `block` runs without the lock held. If it fails, or panics, every slot becomes a `CellComputeException`.
    fn compute(&self, block: impl FnOnce(&mut SlotSetter<T>) -> Outcome<()>) -> Outcome<bool> {
        let slot_count = {
            let mut state = self.lock();
            if std::mem::replace(&mut state.claimed, true) {
                return Ok(false);
            }
            state.slots.len()
        };
        // Without this, readers would wait forever if `block` panics.
        let mut on_panic = FailOnDrop { cell: self, armed: true };
        let mut setter = SlotSetter { values: std::iter::repeat_with(|| None).take(slot_count).collect() };
        let result = block(&mut setter).and_then(|()| setter.finish());
        on_panic.armed = false;
        match result {
            Ok(values) => {
                self.complete(values);
                Ok(true)
            }
            Err(failure) => {
                self.fail(failure.clone());
                Err(failure)
            }
        }
    }

    /// Sets every slot to a `CellComputeException` with this cause.
    fn fail(&self, cause: Throwable) {
        let failure = Throwable::new(CellComputeException(cause));
        let slot_count = self.lock().slots.len();
        self.complete(vec![Value::Failed(failure); slot_count]);
    }

    /// Stores the values of all slots, and then completes the readers that were waiting for them.
    fn complete(&self, values: Vec<Value<T>>) {
        let written = values.iter().cloned().map(Slot::Set).collect();
        let previous = std::mem::replace(&mut self.lock().slots, written);
        // Readers may continue right here, so the lock must be released by now.
        for (slot, value) in previous.into_iter().zip(values) {
            if let Slot::Awaited(deferred) = slot {
                deferred.complete(value);
            }
        }
    }

    /// Locks the state. A poisoned lock is used as it is.
    fn lock(&self) -> MutexGuard<'_, State<T>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// Fails the cell when dropped while armed, which happens only if the writer's block panics.
struct FailOnDrop<'a, T: DeferredValue> {
    cell: &'a Cell<T>,
    armed: bool,
}
impl<T: DeferredValue> Drop for FailOnDrop<'_, T> {
    fn drop(&mut self) {
        if self.armed {
            self.cell.fail(Throwable::message("The block panicked"));
        }
    }
}

/// Sets the slots of a cell that was just claimed. Nothing is visible until all slots are set.
pub struct SlotSetter<T> {
    values: Vec<Option<Value<T>>>,
}
impl<T> SlotSetter<T> {
    /// Sets one slot. Fails if the slot does not exist or has been set before.
    pub fn set(&mut self, slot: usize, value: Value<T>) -> Outcome<()> {
        check_bounds(slot, self.values.len())?;
        if self.values[slot].replace(value).is_some() {
            return Err(IllegalStateException(format!("Slot {slot} has been set more than once.")).into());
        }
        Ok(())
    }

    /// The values of all slots in order. Fails with an `IllegalStateException` if a slot was not set.
    fn finish(self) -> Outcome<Vec<Value<T>>> {
        let count = self.values.len();
        let set_slots = self.values.iter().enumerate().filter(|(_, value)| value.is_some());
        let set_slots = set_slots.fold(0u32, |bits, (slot, _)| bits | 1 << slot);
        let values: Option<Vec<_>> = self.values.into_iter().collect();
        values.ok_or_else(|| {
            IllegalStateException(format!("Not all {count} slots are set. Set slots: {set_slots:b}")).into()
        })
    }
}

/// Fails with an `IndexOutOfBoundsException` unless `slot` is below `size`.
fn check_bounds(slot: usize, size: usize) -> Outcome<()> {
    if slot < size {
        return Ok(());
    }
    Err(IndexOutOfBoundsException(format!("Invalid slotNo {slot} provided for cell with {size} slots")).into())
}

/// A slot number that the cell does not have. The text is the message.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IndexOutOfBoundsException(pub String);
impl fmt::Display for IndexOutOfBoundsException {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}
impl std::error::Error for IndexOutOfBoundsException {}
impl CortenQLException for IndexOutOfBoundsException {}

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
