// Ported from CellTest.kt. A negative slot number cannot be written here.
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::time::Duration;

use cortenql_errors::throwable::{IllegalArgumentException, IllegalStateException};

use super::{failure, TestException};
use crate::deferred::deferred_extensions::as_deferred;
use crate::runtime::cell::{Cell, CellComputeException, IndexOutOfBoundsException, MAX_SLOTS};
use crate::runtime::value::Value::{self, Failed, Sync};

#[tokio::test]
async fn max_slots() {
    let cell = Cell::new(MAX_SLOTS).unwrap();
    cell.compute_if_absent(|setter| (0..MAX_SLOTS).try_for_each(|slot| setter.set(slot, Sync(slot)))).unwrap();
    assert_eq!(0, cell.fetch(0).await.unwrap());
    assert_eq!(MAX_SLOTS - 1, cell.fetch(MAX_SLOTS - 1).await.unwrap());
    failure::<IndexOutOfBoundsException>(cell.fetch(MAX_SLOTS).await);
}

#[test]
fn invalid_slot_counts() {
    let error = failure::<IllegalArgumentException>(Cell::<i32>::new(MAX_SLOTS + 1));
    assert_eq!("Cells must have 1 - 32 slots.", (*error).to_string());
    failure::<IllegalArgumentException>(Cell::<i32>::new(0));
}

#[tokio::test]
async fn write_then_read() {
    let cell = Cell::with_values(3, |setter| {
        setter.set(0, Sync("a"))?;
        setter.set(1, Failed(TestException.into()))?;
        let later = as_deferred(async {
            tokio::time::sleep(Duration::from_millis(5)).await;
            Ok("b")
        });
        setter.set(2, Value::from_deferred(later))
    });
    let cell = cell.unwrap();
    assert_eq!("a", cell.fetch(0).await.unwrap());
    failure::<TestException>(cell.fetch(1).await);
    assert_eq!("b", cell.fetch(2).await.unwrap());
}

#[tokio::test]
async fn read_then_write() {
    let cell = Cell::new(1).unwrap();
    let (first, second) = (cell.get_value(0).unwrap(), cell.get_value(0).unwrap());
    assert!(first.get_completed().is_err());
    cell.compute_if_absent(|setter| setter.set(0, Sync("value"))).unwrap();
    assert_eq!("value", first.wait().await.unwrap());
    assert_eq!("value", second.wait().await.unwrap());
}

#[tokio::test]
async fn only_the_first_writer_writes() {
    let cell = Cell::new(1).unwrap();
    cell.compute_if_unclaimed("should be successful", |setter| setter.set(0, Sync("foo"))).unwrap();
    cell.compute_if_absent(|_| panic!("already claimed")).unwrap();
    let error = failure::<IllegalStateException>(cell.compute_if_unclaimed("should fail", |_| panic!("claimed")));
    assert_eq!("should fail", (*error).to_string());
    assert_eq!("foo", cell.fetch(0).await.unwrap());
}

/// All slots fail, also the one that was set, and both writers and readers are told.
#[tokio::test]
async fn failing_block() {
    let cell = Cell::new(2).unwrap();
    let early = cell.get_value(0).unwrap();
    failure::<TestException>(cell.compute_if_absent(|setter| {
        setter.set(1, Sync("foo"))?;
        Err(TestException.into())
    }));
    let first = failure::<CellComputeException>(cell.fetch(0).await);
    assert!(first.same(&cell.fetch(1).await.unwrap_err()));
    assert!(first.same(&early.wait().await.unwrap_err()));
    assert_eq!("Cell.compute block failed", (*first).to_string());
    assert!(first.throwable_cause().unwrap().is::<TestException>());
}

#[tokio::test]
async fn slots_must_be_set_exactly_once() {
    let cell = Cell::new(3).unwrap();
    let error = failure::<IllegalStateException>(cell.compute_if_absent(|setter| {
        setter.set(0, Sync("foo"))?;
        setter.set(2, Sync("bar"))
    }));
    assert_eq!("Not all 3 slots are set. Set slots: 101", (*error).to_string());
    let error = failure::<CellComputeException>(cell.fetch(0).await);
    assert!(error.throwable_cause().unwrap().is::<IllegalStateException>());

    let cell = Cell::new(1).unwrap();
    let error = failure::<IllegalStateException>(cell.compute_if_absent(|setter| {
        setter.set(0, Sync("foo"))?;
        setter.set(0, Sync("bar"))
    }));
    assert_eq!("Slot 0 has been set more than once.", (*error).to_string());
    failure::<CellComputeException>(cell.fetch(0).await);

    let cell = Cell::new(1).unwrap();
    let error = failure::<IndexOutOfBoundsException>(cell.compute_if_absent(|setter| setter.set(1, Sync("foo"))));
    assert_eq!("Invalid slotNo 1 provided for cell with 1 slots", (*error).to_string());
}

/// Not in upstream, where readers would wait forever.
#[test]
fn panicking_block() {
    let cell = Cell::<i32>::new(1).unwrap();
    let reader = cell.get_value(0).unwrap();
    assert!(catch_unwind(AssertUnwindSafe(|| cell.compute_if_absent(|_| panic!("expected")).map(|_| ()))).is_err());
    failure::<CellComputeException>(reader.get_completed());
}
