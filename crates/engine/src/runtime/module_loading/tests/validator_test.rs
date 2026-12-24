// Ported from ValidatorTest.kt
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

use cortenql_errors::throwable::IllegalArgumentException;

use crate::runtime::module_loading::validator::{Invalid, Unvalidated, Validator};
use crate::runtime::tests::failure;

#[test]
fn unvalidated_and_invalid() {
    Unvalidated.validate(&1).unwrap();
    failure::<IllegalArgumentException>(Invalid.validate(&1));
}

#[test]
fn lists_stop_at_the_first_failure() {
    let calls = Arc::new(AtomicUsize::new(0));
    let count = || -> Arc<dyn Validator<i32>> {
        let calls = calls.clone();
        Arc::new(move |_: &i32| {
            calls.fetch_add(1, Ordering::Relaxed);
            Ok(())
        })
    };
    vec![count(), count()].validate(&1).unwrap();
    assert_eq!(2, calls.swap(0, Ordering::Relaxed));
    let invalid: Arc<dyn Validator<i32>> = Arc::new(Invalid);
    failure::<IllegalArgumentException>(vec![count(), invalid, count()].validate(&1));
    assert_eq!(1, calls.load(Ordering::Relaxed));
    Vec::<Arc<dyn Validator<i32>>>::new().validate(&1).unwrap();
}
