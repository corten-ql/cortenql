//! Reads a value at a path of selections out of resolved object data.
//!
//! Variables that come from a field use it, see `variables_resolver::FromField`. The counterpart for
//! arguments is `input_value_reader`.
use std::sync::Arc;

use cortenql_errors::throwable::{IllegalArgumentException, IllegalStateException, Throwable};

use crate::api::engine_object_data::SyncEngineObjectData;
use crate::api::engine_value::EngineValue;

/// Reads a value at a path of selections through nested objects. The path can end at any value,
/// but it cannot go through a list. A null on the way gives null.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EngineDataReader {
    path: Vec<String>,
}
impl EngineDataReader {
    /// Fails if an element of the path is empty. An empty path is allowed and reads the object itself.
    pub fn new(path: Vec<String>) -> Result<Self, IllegalArgumentException> {
        if path.iter().any(String::is_empty) {
            return Err(IllegalArgumentException(format!("Path contains empty elements: {}", path.join(", "))));
        }
        Ok(Self { path })
    }
    /// The selections to follow, from the outermost to the innermost.
    pub(crate) fn path(&self) -> &[String] {
        &self.path
    }

    /// Follows the path from `data` and returns the value at its end.
    ///
    /// Fails with an `IllegalStateException` if a step before the end is neither null nor a resolved
    /// object, and with the error of a selection that is unset or failed.
    pub fn read(&self, data: &Arc<dyn SyncEngineObjectData>) -> Result<EngineValue, Throwable> {
        let mut value = EngineValue::from(data.clone());
        for (step, selection) in self.path.iter().enumerate() {
            let object = match &value {
                EngineValue::Null => break,
                EngineValue::Object(data) => data.as_sync(),
                _ => None,
            };
            let object = object.ok_or_else(|| {
                let path = self.path.join(".");
                IllegalStateException(format!(
                    "Expected an EngineObjectData.Sync at step {step} of path {path}, but found {value:?}"
                ))
            })?;
            value = object.get(selection)?;
        }
        Ok(value)
    }
}
