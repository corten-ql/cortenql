//! Reads the fields of a materialized object for the execution.
//!
//! `execution::field_resolver` gets a reader from `MatParameters::reader` once the ledger covers the selected
//! fields, and uses it instead of a resolver for the fields that the reader can fetch.
use std::sync::Arc;

use cortenql_errors::throwable::Throwable;
use serde_json::Value as JsonValue;

use super::{KeyTree, LedgerSource, MatLedger, MatPath};
use crate::api::engine_value::EngineValue;
use crate::api::materialized_field_value_reader::{MaterializedFieldValueReader, ReadResult};
use crate::deferred::deferred::Outcome;
use crate::runtime::execution::object_engine_result::Key;

/// Reads the fields of one object from the materialization that has exactly that field, with the
/// same alias and arguments.
///
/// A reader can also be a failure, which every read then returns.
#[derive(Clone)]
pub struct LedgerReader(Outcome<Ready>);

/// What a working reader needs.
#[derive(Clone)]
struct Ready {
    ledger: Arc<dyn MatLedger>,
    /// From the root of the ledger to the object.
    path: MatPath,
    /// What was requested of the object at `path`.
    requested: KeyTree,
    /// Reads the field from the object that the ledger found.
    field_value_reader: Arc<dyn MaterializedFieldValueReader>,
    /// The global ID, if the object at the start of the path is a reference to a node.
    root_node_id: Option<String>,
}

impl LedgerReader {
    /// A reader for the object at `path`.
    ///
    /// `requested_shape` has the fields that the ledger is responsible for, from its root.
    pub fn new(
        ledger: Arc<dyn MatLedger>,
        path: MatPath,
        requested_shape: &KeyTree,
        field_value_reader: Arc<dyn MaterializedFieldValueReader>,
        root_node_id: Option<String>,
    ) -> Self {
        let requested = requested_shape.subtree_at(&path);
        Self(Ok(Ready { ledger, path, requested, field_value_reader, root_node_id }))
    }

    /// A reader that fails with this for every field.
    pub fn failed(failure: Throwable) -> Self {
        Self(Err(failure))
    }

    /// The parts of a working reader, or the failure of a failed one.
    fn ready(&self) -> Outcome<&Ready> {
        self.0.as_ref().map_err(Throwable::clone)
    }

    /// Whether the field is read from the ledger and not resolved: it was requested of this object, or it is
    /// the ID of a node reference.
    ///
    /// A reader that failed claims every field, so that the failure is reported.
    pub fn can_fetch(&self, key: &Key) -> bool {
        self.ready().map_or(true, |reader| {
            reader.node_id(key).is_some() || reader.requested.contains_key(reader.path.terminal_type(), key)
        })
    }

    /// Reads the field, waiting for its materialization if needed.
    ///
    /// The value is null, with `field_is_missing` set accordingly, if an object on the path is null or lacks
    /// a field. Fails if the reader failed, the materialization of the field failed or no result covers it.
    pub async fn read(&self, key: &Key) -> Outcome<ReadResult> {
        let reader = self.ready()?;
        if let Some(id) = reader.node_id(key) {
            return Ok(id);
        }
        match reader.ledger.resolve_source(&reader.path, key).await? {
            LedgerSource::Resolved(Some(source)) => {
                reader.field_value_reader.read(&*source, key.name(), key.response_key()).await
            }
            other => Ok(without_object(&other)),
        }
    }

    /// `None` if [`read`](Self::read) has to be used, because it must wait.
    pub fn read_if_ready(&self, key: &Key) -> Outcome<Option<ReadResult>> {
        let reader = self.ready()?;
        if let Some(id) = reader.node_id(key) {
            return Ok(Some(id));
        }
        match reader.ledger.resolve_source_if_ready(&reader.path, key)? {
            None => Ok(None),
            Some(LedgerSource::Resolved(Some(source))) => {
                reader.field_value_reader.read_if_ready(&*source, key.name(), key.response_key())
            }
            Some(other) => Ok(Some(without_object(&other))),
        }
    }

    /// The value of `read`, where a missing field is null.
    pub async fn fetch_or_null(&self, key: &Key) -> Outcome<EngineValue> {
        Ok(self.read(key).await?.value)
    }
}

impl Ready {
    /// A reference to a node knows its ID without fetching anything.
    fn node_id(&self, key: &Key) -> Option<ReadResult> {
        let id = self.root_node_id.as_ref().filter(|_| *key.name() == "id" && self.path.segments.is_empty())?;
        Some(ReadResult { value: JsonValue::String(id.clone()).into(), field_is_missing: false })
    }
}

/// The result of a read that did not reach an object: null, and missing if a field on the way was missing.
fn without_object(source: &LedgerSource) -> ReadResult {
    ReadResult { value: EngineValue::Null, field_is_missing: matches!(source, LedgerSource::Missing) }
}
