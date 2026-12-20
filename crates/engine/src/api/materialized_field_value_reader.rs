//! Reads fields out of objects that a resolver returned whole, for selective resolvers (`runtime::mat`).
//!
//! The default reader finds fields by their name in the schema.
use cortenql_errors::throwable::Throwable;
use futures_util::future::{BoxFuture, FutureExt};

use crate::api::engine_object_data::EngineObjectData;
use crate::api::engine_value::EngineValue;
use crate::api::resolution_policy::ResolutionPolicy;

/// What reading a field of a materialized object gave.
#[derive(Debug, Clone, PartialEq)]
pub struct ReadResult {
    /// The value of the field. Null if the field is missing.
    pub value: EngineValue,
    /// The object does not have the field at all, as opposed to having null.
    pub field_is_missing: bool,
}

/// Reads the fields of materialized objects.
///
/// The object was fetched for the arguments of the field, so the field name and the response key
/// (the alias, or else the field name) are enough to find the value. A field with an object type
/// must give an object or a list of objects.
pub trait MaterializedFieldValueReader: Send + Sync {
    /// Objects for which this is false are always resolved normally.
    fn supports_materialization(&self, _source: &dyn EngineObjectData) -> bool {
        true
    }
    /// Reads the field and waits for it if it is still resolving.
    fn read<'a>(
        &'a self,
        source: &'a dyn EngineObjectData,
        field_name: &'a str,
        response_key: &'a str,
    ) -> BoxFuture<'a, Result<ReadResult, Throwable>>;
    /// `None` if [`read`](Self::read) has to be used, because the value is not available yet.
    fn read_if_ready(
        &self,
        _source: &dyn EngineObjectData,
        _field_name: &str,
        _response_key: &str,
    ) -> Result<Option<ReadResult>, Throwable> {
        Ok(None)
    }
    /// Reads a value to find out which fields below it are there. `None` skips a field whose failure
    /// will be reported when it is read for real.
    fn read_for_coverage<'a>(
        &'a self,
        source: &'a dyn EngineObjectData,
        field_name: &'a str,
        response_key: &'a str,
    ) -> BoxFuture<'a, Result<Option<ReadResult>, Throwable>> {
        self.read(source, field_name, response_key).map(|result| result.map(Some)).boxed()
    }
    /// How the fields of a nested object are resolved.
    fn resolution_policy(&self, _source: &dyn EngineObjectData, inherited: ResolutionPolicy) -> ResolutionPolicy {
        inherited
    }
}

/// Reads fields by their name in the schema.
#[derive(Debug, Clone, Copy, Default)]
pub struct DefaultMaterializedFieldValueReader;
impl MaterializedFieldValueReader for DefaultMaterializedFieldValueReader {
    fn read<'a>(
        &'a self,
        source: &'a dyn EngineObjectData,
        field_name: &'a str,
        _response_key: &'a str,
    ) -> BoxFuture<'a, Result<ReadResult, Throwable>> {
        async move {
            let value = source.fetch_or_null(field_name).await?;
            let field_is_missing = value.is_null() && is_missing(source.fetch_selections().await, field_name)?;
            Ok(ReadResult { value, field_is_missing })
        }
        .boxed()
    }
    fn read_if_ready(
        &self,
        source: &dyn EngineObjectData,
        field_name: &str,
        _response_key: &str,
    ) -> Result<Option<ReadResult>, Throwable> {
        let Some(source) = source.as_sync() else { return Ok(None) };
        let value = source.get_or_null(field_name)?;
        let field_is_missing = value.is_null() && is_missing(source.get_selections(), field_name)?;
        Ok(Some(ReadResult { value, field_is_missing }))
    }
}

/// Some objects cannot list their selections. Their fields do not count as missing.
fn is_missing(selections: Result<Vec<String>, Throwable>, field_name: &str) -> Result<bool, Throwable> {
    match selections {
        Ok(selections) => Ok(!selections.iter().any(|selection| selection == field_name)),
        Err(error) if error.is_cancellation() => Err(error),
        Err(_) => Ok(false),
    }
}
