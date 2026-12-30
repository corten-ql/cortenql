//! Turns the arguments of a connection field into an offset and a limit.
use cortenql_errors::error::{Error, InvalidArgumentError};
use cortenql_errors::types::shortened;

use crate::api::support::offset_cursor_codec::decode;

/// A negative offset counts from the end, for when the total count is needed but not known.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OffsetLimit {
    /// How many items come before the page. Negative if it counts from the end.
    pub offset: i32,
    /// How many items the page has at most.
    pub limit: i32,
}

/// An `InvalidArgumentError` with this message.
fn invalid<T>(message: String) -> Result<T, Error> {
    Err(InvalidArgumentError(message).into())
}

/// The page that the arguments ask for. They are valid: the sizes are positive, the cursors are read, and there is only
/// one direction.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RequestedPage {
    /// The items after a cursor, or the first ones.
    Forward {
        /// How many items the client wants, if it says so.
        first: Option<i32>,
        /// The position of the item before the page. It is less than `i32::MAX`.
        after: Option<i32>,
    },
    /// The items before a cursor, or the last ones.
    Backward {
        /// How many items the client wants, if it says so.
        last: Option<i32>,
        /// The position of the item after the page.
        before: Option<i32>,
    },
}

/// Reads the arguments of a forward page. Fails if `first` is not positive or `after` is not a valid cursor.
pub fn check_forward(first: Option<i32>, after: Option<&str>) -> Result<RequestedPage, Error> {
    if let Some(first) = first.filter(|first| *first <= 0) {
        return invalid(format!("first must be positive, got: {first}"));
    }
    let Some(cursor) = after else { return Ok(RequestedPage::Forward { first, after: None }) };
    match decode(cursor) {
        Err(_) => invalid(format!("Invalid after cursor: {}", shortened(cursor))),
        Ok(i32::MAX) => invalid(format!("after cursor cannot advance beyond Int.MAX_VALUE: {}", shortened(cursor))),
        Ok(after) => Ok(RequestedPage::Forward { first, after: Some(after) }),
    }
}

/// Reads the arguments of a backward page. Fails if `last` is not positive or `before` is not a valid cursor.
pub fn check_backward(last: Option<i32>, before: Option<&str>) -> Result<RequestedPage, Error> {
    if let Some(last) = last.filter(|last| *last <= 0) {
        return invalid(format!("last must be positive, got: {last}"));
    }
    let Some(cursor) = before else { return Ok(RequestedPage::Backward { last, before: None }) };
    match decode(cursor) {
        Err(_) => invalid(format!("Invalid before cursor: {}", shortened(cursor))),
        Ok(before) => Ok(RequestedPage::Backward { last, before: Some(before) }),
    }
}

/// Reads the arguments of a field that has those of both directions. Also fails if both are used. Without any, it is the
/// first page.
pub fn check_multidirectional(
    first: Option<i32>,
    after: Option<&str>,
    last: Option<i32>,
    before: Option<&str>,
) -> Result<RequestedPage, Error> {
    let forward = check_forward(first, after)?;
    let backward = check_backward(last, before)?;
    let is_forward = first.is_some() || after.is_some();
    let is_backward = last.is_some() || before.is_some();
    if is_forward && is_backward {
        return invalid("Cannot mix forward (first/after) and backward (last/before) pagination".into());
    }
    Ok(if is_backward { backward } else { forward })
}

impl RequestedPage {
    /// Where the page is in the list. It has `default_page_size` items if the client did not say how many.
    ///
    /// Without `before`, the offset of a backward page can only be known if the total count is. A `before` beyond the end
    /// stands for the end, if the total count is known: items can be gone since the client got the cursor.
    pub fn offset_limit(self, total_count: Option<i32>, default_page_size: i32) -> OffsetLimit {
        match self {
            Self::Forward { first, after } => {
                OffsetLimit { offset: after.map_or(0, |after| after + 1), limit: first.unwrap_or(default_page_size) }
            }
            Self::Backward { last, before } => {
                let limit = last.unwrap_or(default_page_size);
                match before.into_iter().chain(total_count).min() {
                    Some(end) => OffsetLimit { offset: (end - limit).max(0), limit: limit.min(end) },
                    None => OffsetLimit { offset: -limit, limit },
                }
            }
        }
    }
}

/// Whether the offset depends on the number of items: only `last` is given.
pub fn multidirectional_requires_total_count(
    first: Option<i32>,
    after: Option<&str>,
    last: Option<i32>,
    before: Option<&str>,
) -> bool {
    first.is_none() && after.is_none() && last.is_some() && before.is_none()
}
