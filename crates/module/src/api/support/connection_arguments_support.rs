//! Turns the arguments of a connection field into an offset and a limit.
use cortenql_errors::exceptions::shortened;
use cortenql_errors::throwable::{IllegalArgumentException, Throwable};

use crate::api::support::offset_cursor_codec::{decode, is_valid};

/// A negative offset counts from the end, for when the total count is needed but not known.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OffsetLimit {
    /// How many items come before the page. Negative if it counts from the end.
    pub offset: i32,
    /// How many items the page has at most.
    pub limit: i32,
}

/// An `IllegalArgumentException` with this message.
fn invalid<T>(message: String) -> Result<T, Throwable> {
    Err(IllegalArgumentException(message).into())
}

/// Fails if `first` is not positive or `after` is not a valid cursor.
pub fn validate_forward(first: Option<i32>, after: Option<&str>) -> Result<(), Throwable> {
    if let Some(first) = first.filter(|first| *first <= 0) {
        return invalid(format!("first must be positive, got: {first}"));
    }
    let Some(after) = after else { return Ok(()) };
    match decode(after) {
        Err(_) => invalid(format!("Invalid after cursor: {}", shortened(after))),
        Ok(i32::MAX) => invalid(format!("after cursor cannot advance beyond Int.MAX_VALUE: {}", shortened(after))),
        Ok(_) => Ok(()),
    }
}

/// Fails if `last` is not positive or `before` is not a valid cursor.
pub fn validate_backward(last: Option<i32>, before: Option<&str>) -> Result<(), Throwable> {
    if let Some(last) = last.filter(|last| *last <= 0) {
        return invalid(format!("last must be positive, got: {last}"));
    }
    match before.filter(|before| !is_valid(before)) {
        Some(before) => invalid(format!("Invalid before cursor: {}", shortened(before))),
        None => Ok(()),
    }
}

/// The arguments can not be for both directions.
pub fn validate_multidirectional(
    first: Option<i32>,
    after: Option<&str>,
    last: Option<i32>,
    before: Option<&str>,
) -> Result<(), Throwable> {
    validate_forward(first, after)?;
    validate_backward(last, before)?;
    if (first.is_some() || after.is_some()) && (last.is_some() || before.is_some()) {
        return invalid("Cannot mix forward (first/after) and backward (last/before) pagination".into());
    }
    Ok(())
}

/// Whether the offset of a backward page depends on the number of items: without `before`, the page is at
/// the end of the list.
pub fn backward_requires_total_count(before: Option<&str>) -> bool {
    before.is_none()
}

/// Whether the offset depends on the number of items: only `last` is given.
pub fn multidirectional_requires_total_count(
    first: Option<i32>,
    after: Option<&str>,
    last: Option<i32>,
    before: Option<&str>,
) -> bool {
    first.is_none() && after.is_none() && last.is_some() && backward_requires_total_count(before)
}

/// Fails if the total count is negative.
fn validate_total_count(total_count: Option<i32>) -> Result<(), Throwable> {
    match total_count.filter(|count| *count < 0) {
        Some(count) => invalid(format!("totalCount must be non-negative, got: {count}")),
        None => Ok(()),
    }
}

/// The page after the cursor `after`, or from the start of the list, with `first` or `default_page_size`
/// items. Fails if the arguments are invalid.
pub fn forward_offset_limit(
    first: Option<i32>,
    after: Option<&str>,
    default_page_size: i32,
) -> Result<OffsetLimit, Throwable> {
    validate_forward(first, after)?;
    let offset = after.map(decode).transpose()?.map_or(0, |after| after + 1);
    Ok(OffsetLimit { offset, limit: first.unwrap_or(default_page_size) })
}

/// Without `before`, the offset can only be known if the total count is. A `before` beyond the end stands for the end, if
/// the total count is known: items can be gone since the client got the cursor.
pub fn backward_offset_limit(
    last: Option<i32>,
    before: Option<&str>,
    total_count: Option<i32>,
    default_page_size: i32,
) -> Result<OffsetLimit, Throwable> {
    validate_backward(last, before)?;
    validate_total_count(total_count)?;
    let limit = last.unwrap_or(default_page_size);
    let before = before.map(decode).transpose()?;
    Ok(match before.into_iter().chain(total_count).min() {
        Some(end) => OffsetLimit { offset: (end - limit).max(0), limit: limit.min(end) },
        None => OffsetLimit { offset: -limit, limit },
    })
}

/// Without arguments, this is the first page.
pub fn multidirectional_offset_limit(
    first: Option<i32>,
    after: Option<&str>,
    last: Option<i32>,
    before: Option<&str>,
    total_count: Option<i32>,
    default_page_size: i32,
) -> Result<OffsetLimit, Throwable> {
    validate_multidirectional(first, after, last, before)?;
    validate_total_count(total_count)?;
    if last.is_some() || before.is_some() {
        backward_offset_limit(last, before, total_count, default_page_size)
    } else {
        forward_offset_limit(first, after, default_page_size)
    }
}
