//! Plain Rust code that both modules and the app use.
use cortenql::prelude::*;
use cortenql::IllegalArgumentException;
use std::time::SystemTime;

/// How many items a list has at most.
pub fn page_size(limit: Option<i32>) -> Result<usize> {
    let limit = limit.unwrap_or(10);
    usize::try_from(limit).map_err(|_| invalid(format!("The limit must not be negative: {limit}")))
}

/// The error for invalid input or a missing item.
pub fn invalid(message: String) -> Throwable {
    IllegalArgumentException(message).into()
}

/// Owned copies of the strings.
pub fn strings(values: &[&str]) -> Vec<String> {
    values.iter().map(|value| value.to_string()).collect()
}

/// For the fields `created` and `edited`.
pub fn now() -> String {
    chrono::DateTime::<chrono::Utc>::from(SystemTime::now()).to_rfc3339()
}
