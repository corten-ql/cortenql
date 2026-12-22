// Ported from CellTest.kt.
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::time::Duration;

use super::{failure, TestException};
use crate::deferred::deferred_extensions::as_deferred;
use crate::runtime::cell::{Cell, CellComputeException};
use crate::runtime::value::Value::{self, Failed, Ready};

#[tokio::test]
async fn write_then_read() {
    let later = as_deferred(async {
        tokio::time::sleep(Duration::from_millis(5)).await;
        Ok("b")
    });
    let cell = Cell::from([Failed(TestException.into()), Value::from_deferred(later)]);
    failure::<TestException>(cell.fetch(0).await);
    assert_eq!("b", cell.fetch(1).await.unwrap());
    cell.compute_if_absent(|| panic!("already written")).unwrap();
}

#[tokio::test]
async fn read_then_write() {
    let cell = Cell::default();
    let (first, second) = (cell.get_value(0), cell.get_value(1));
    assert!(first.get_completed().is_err());
    cell.compute_if_absent(|| Ok([Ready("raw"), Ready("check")])).unwrap();
    assert_eq!("raw", first.wait().await.unwrap());
    assert_eq!("check", second.wait().await.unwrap());
    assert_eq!(Ready("raw"), cell.get_value(0));
}

#[test]
fn only_the_first_writer_writes() {
    let cell = Cell::default();
    cell.compute_if_absent(|| {
        // Also while the first one is still at it.
        cell.compute_if_absent(|| panic!("already claimed"))?;
        Ok([Ready("foo"), Ready("bar")])
    })
    .unwrap();
    cell.compute_if_absent(|| panic!("already claimed")).unwrap();
    assert_eq!(Ready("foo"), cell.get_value(0));
}

/// Both slots fail, and both writers and readers are told.
#[tokio::test]
async fn failing_block() {
    let cell = Cell::<i32>::default();
    let early = cell.get_value(0);
    failure::<TestException>(cell.compute_if_absent(|| Err(TestException.into())));
    let first = failure::<CellComputeException>(cell.fetch(0).await);
    assert!(first.same(&cell.fetch(1).await.unwrap_err()));
    assert!(first.same(&early.wait().await.unwrap_err()));
    assert_eq!("Cell.compute block failed", (*first).to_string());
    assert!(first.throwable_cause().unwrap().is::<TestException>());
}

/// Otherwise its readers would wait forever.
#[tokio::test]
async fn panicking_block() {
    let cell = Cell::<i32>::default();
    let block = || cell.compute_if_absent(|| panic!("broken"));
    assert!(catch_unwind(AssertUnwindSafe(block)).is_err());
    failure::<CellComputeException>(cell.fetch(0).await);
}
