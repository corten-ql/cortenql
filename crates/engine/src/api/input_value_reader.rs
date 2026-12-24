//! Reads a value at a path out of coerced arguments.
//!
//! Variables that come from an argument use it, see `variables_resolver::FromArgument`. The counterpart
//! for object data is `engine_data_reader`.
use cortenql_errors::throwable::{IllegalArgumentException, IllegalStateException};
use serde_json::Value;

use crate::api::JsonMap;

/// Reads a value at a path through nested input objects. The path can end at any value, but it
/// cannot go through a list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct InputValueReader {
    path: Vec<String>,
}
impl InputValueReader {
    /// Fails for an empty path.
    pub fn new(path: Vec<String>) -> Result<Self, IllegalArgumentException> {
        if path.is_empty() {
            return Err(IllegalArgumentException("path may not be empty".into()));
        }
        Ok(Self { path })
    }
    /// The name of the argument, followed by the names of input fields.
    pub fn path(&self) -> &[String] {
        &self.path
    }

    /// Gives null if a step on the way is null, and `None` if one is missing.
    pub fn read(&self, map: &JsonMap) -> Result<Option<Value>, IllegalStateException> {
        let mut fields = map;
        for (i, segment) in self.path.iter().enumerate() {
            let Some(value) = fields.get(segment) else { return Ok(None) };
            if value.is_null() || i + 1 == self.path.len() {
                return Ok(Some(value.clone()));
            }
            fields = value
                .as_object()
                .ok_or_else(|| IllegalStateException(format!("Expected Map value but found: {value}")))?;
        }
        unreachable!("the path is not empty")
    }
}
