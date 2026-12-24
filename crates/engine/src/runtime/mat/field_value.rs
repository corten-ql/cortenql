//! Reads fields out of objects that a resolver returned whole, for selective resolvers.
//!
//! The object was fetched for the arguments of the field, so the name of the field in the schema is enough to
//! find the value.
use cortenql_errors::throwable::Throwable;

use crate::api::engine_object_data::EngineObjectData;
use crate::api::engine_value::EngineValue;
use crate::runtime::value::Outcome;

/// What reading a field of a materialized object gave.
#[derive(Debug, Clone, PartialEq)]
pub struct ReadResult {
    /// The value of the field. Null if the field is missing.
    pub value: EngineValue,
    /// The object does not have the field at all, as opposed to having null.
    pub field_is_missing: bool,
}

/// Reads the field and waits for it if it is still resolving.
pub async fn read_field(source: &dyn EngineObjectData, field_name: &str) -> Outcome<ReadResult> {
    let value = source.fetch_or_null(field_name).await?;
    let field_is_missing = value.is_null() && is_missing(source.fetch_selections().await, field_name)?;
    Ok(ReadResult { value, field_is_missing })
}

/// `None` if [`read_field`] has to be used, because the value is not available yet.
pub fn read_field_if_ready(source: &dyn EngineObjectData, field_name: &str) -> Outcome<Option<ReadResult>> {
    let Some(source) = source.as_sync() else { return Ok(None) };
    let value = source.get_or_null(field_name)?;
    let field_is_missing = value.is_null() && is_missing(source.get_selections(), field_name)?;
    Ok(Some(ReadResult { value, field_is_missing }))
}

/// Some objects cannot list their selections. Their fields do not count as missing.
fn is_missing(selections: Result<Vec<String>, Throwable>, field_name: &str) -> Result<bool, Throwable> {
    match selections {
        Ok(selections) => Ok(!selections.iter().any(|selection| selection == field_name)),
        Err(error) if error.is_cancellation() => Err(error),
        Err(_) => Ok(false),
    }
}
