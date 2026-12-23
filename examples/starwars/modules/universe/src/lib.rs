//! Planets, species, starships and vehicles.
mod planets;
mod species;
mod starships;
mod vehicles;

use cortenql::prelude::*;
use cortenql::IllegalArgumentException;
use std::time::SystemTime;

cortenql::module!();

/// The other system of this module.
#[provide]
#[derive(Default)]
struct UniverseCatalog;
impl UniverseCatalog {
    /// What the system knows about this key.
    fn fetch_data(&self, key: &str) -> String {
        format!("universe-catalog-db:{key}")
    }
}

/// How many items a list has at most.
fn page_size(limit: Option<i32>) -> Result<usize> {
    let limit = limit.unwrap_or(10);
    usize::try_from(limit).map_err(|_| invalid(format!("The limit must not be negative: {limit}")))
}

/// The error for invalid input or a missing item.
fn invalid(message: String) -> Throwable {
    IllegalArgumentException(message).into()
}

/// Owned copies of the strings.
fn strings(values: &[&str]) -> Vec<String> {
    values.iter().map(|value| value.to_string()).collect()
}

/// For the fields `created` and `edited`.
fn now() -> String {
    chrono::DateTime::<chrono::Utc>::from(SystemTime::now()).to_rfc3339()
}
