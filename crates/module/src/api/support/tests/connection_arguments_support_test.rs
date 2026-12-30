// Ported from ConnectionArgumentsSupportTest.kt
use cortenql_errors::error::{Error, InvalidArgumentError};

use crate::api::support::connection_arguments_support::*;
use crate::api::support::offset_cursor_codec::encode;

fn bounds(offset: i32, limit: i32) -> OffsetLimit {
    OffsetLimit { offset, limit }
}
fn forward_offset_limit(first: Option<i32>, after: Option<&str>, default_size: i32) -> Result<OffsetLimit, Error> {
    Ok(check_forward(first, after)?.offset_limit(None, default_size))
}
fn backward_offset_limit(
    last: Option<i32>,
    before: Option<&str>,
    total_count: Option<i32>,
    default_size: i32,
) -> Result<OffsetLimit, Error> {
    Ok(check_backward(last, before)?.offset_limit(total_count, default_size))
}
fn multidirectional_offset_limit(
    first: Option<i32>,
    after: Option<&str>,
    last: Option<i32>,
    before: Option<&str>,
    total_count: Option<i32>,
    default_size: i32,
) -> Result<OffsetLimit, Error> {
    Ok(check_multidirectional(first, after, last, before)?.offset_limit(total_count, default_size))
}
#[track_caller]
fn assert_invalid<T: std::fmt::Debug>(result: Result<T, Error>, message: &str) {
    let error = result.unwrap_err();
    assert!(error.is::<InvalidArgumentError>());
    assert_eq!(message, error.to_string());
}

#[test]
fn forward() {
    let after = encode(2).unwrap();
    assert_eq!(bounds(0, 3), forward_offset_limit(Some(3), None, 20).unwrap());
    assert_eq!(bounds(3, 3), forward_offset_limit(Some(3), Some(&after), 20).unwrap());
    assert_eq!(bounds(0, 20), forward_offset_limit(None, None, 20).unwrap());
    assert_invalid(forward_offset_limit(Some(0), None, 20), "first must be positive, got: 0");
    assert_invalid(check_forward(Some(3), Some("invalid!!")), "Invalid after cursor: invalid!!");
    // The response has the error once for each object with the field.
    let long = "é".repeat(100_000);
    assert_invalid(check_forward(None, Some(&long)), &format!("Invalid after cursor: {}...", "é".repeat(200)));
    let last = encode(i32::MAX).unwrap();
    let message = format!("after cursor cannot advance beyond Int.MAX_VALUE: {last}");
    assert_invalid(forward_offset_limit(Some(3), Some(&last), 20), &message);
}

#[test]
fn backward() {
    let before = encode(7).unwrap();
    assert_eq!(bounds(-3, 3), backward_offset_limit(Some(3), None, None, 20).unwrap());
    assert_eq!(bounds(7, 3), backward_offset_limit(Some(3), None, Some(10), 20).unwrap());
    assert_eq!(bounds(0, 10), backward_offset_limit(None, None, Some(10), 20).unwrap());
    // The cursor counts, and not the total.
    for total_count in [None, Some(100)] {
        assert_eq!(bounds(4, 3), backward_offset_limit(Some(3), Some(&before), total_count, 20).unwrap());
        assert_eq!(bounds(0, 7), backward_offset_limit(Some(9), Some(&before), total_count, 20).unwrap());
    }
    assert_invalid(check_backward(Some(0), None), "last must be positive, got: 0");
    assert_invalid(backward_offset_limit(Some(3), Some("invalid!!"), None, 20), "Invalid before cursor: invalid!!");
}

#[test]
fn both_directions() {
    let cursor = encode(7).unwrap();
    let cursor = Some(&*cursor);
    let get = |first, last, before| multidirectional_offset_limit(first, None, last, before, None, 20);
    assert_eq!(bounds(0, 3), get(Some(3), None, None).unwrap());
    assert_eq!(bounds(4, 3), get(None, Some(3), cursor).unwrap());
    assert_eq!(bounds(0, 20), get(None, None, None).unwrap());
    assert_eq!(bounds(7, 3), multidirectional_offset_limit(None, None, Some(3), None, Some(10), 20).unwrap());
    let message = "Cannot mix forward (first/after) and backward (last/before) pagination";
    assert_invalid(get(Some(3), Some(3), None), message);
    assert_invalid(check_multidirectional(None, cursor, None, cursor), message);

    assert!(!multidirectional_requires_total_count(None, None, None, None));
    assert!(!multidirectional_requires_total_count(Some(3), None, None, None));
    assert!(multidirectional_requires_total_count(None, None, Some(3), None));
    assert!(!multidirectional_requires_total_count(None, None, Some(3), cursor));
}
