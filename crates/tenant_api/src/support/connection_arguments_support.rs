//! Turns the arguments of a connection field into an offset and a limit.
use viaduct_errors::throwable::{IllegalArgumentException, Throwable};

use crate::support::offset_cursor_codec::{decode, is_valid};

/// A negative offset counts from the end, for when the total count is needed but not known.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OffsetLimit {
    pub offset: i32,
    pub limit: i32,
}

fn invalid<T>(message: String) -> Result<T, Throwable> {
    Err(IllegalArgumentException(message).into())
}

pub fn validate_forward(first: Option<i32>, after: Option<&str>) -> Result<(), Throwable> {
    if let Some(first) = first.filter(|first| *first <= 0) {
        return invalid(format!("first must be positive, got: {first}"));
    }
    let Some(after) = after else { return Ok(()) };
    match decode(after) {
        Err(_) => invalid(format!("Invalid after cursor: {after}")),
        Ok(i32::MAX) => invalid(format!("after cursor cannot advance beyond Int.MAX_VALUE: {after}")),
        Ok(_) => Ok(()),
    }
}

pub fn validate_backward(last: Option<i32>, before: Option<&str>) -> Result<(), Throwable> {
    if let Some(last) = last.filter(|last| *last <= 0) {
        return invalid(format!("last must be positive, got: {last}"));
    }
    match before.filter(|before| !is_valid(before)) {
        Some(before) => invalid(format!("Invalid before cursor: {before}")),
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

pub fn backward_requires_total_count(before: Option<&str>) -> bool {
    before.is_none()
}

pub fn multidirectional_requires_total_count(
    first: Option<i32>,
    after: Option<&str>,
    last: Option<i32>,
    before: Option<&str>,
) -> bool {
    first.is_none() && after.is_none() && last.is_some() && backward_requires_total_count(before)
}

fn validate_total_count(total_count: Option<i32>) -> Result<(), Throwable> {
    match total_count.filter(|count| *count < 0) {
        Some(count) => invalid(format!("totalCount must be non-negative, got: {count}")),
        None => Ok(()),
    }
}

pub fn forward_offset_limit(
    first: Option<i32>,
    after: Option<&str>,
    default_page_size: i32,
) -> Result<OffsetLimit, Throwable> {
    validate_forward(first, after)?;
    let offset = after.map(decode).transpose()?.map_or(0, |after| after + 1);
    Ok(OffsetLimit { offset, limit: first.unwrap_or(default_page_size) })
}

/// Without `before`, the offset can only be known if the total count is.
pub fn backward_offset_limit(
    last: Option<i32>,
    before: Option<&str>,
    total_count: Option<i32>,
    default_page_size: i32,
) -> Result<OffsetLimit, Throwable> {
    validate_backward(last, before)?;
    validate_total_count(total_count)?;
    let limit = last.unwrap_or(default_page_size);
    Ok(match before.map(decode).transpose()?.or(total_count) {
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
