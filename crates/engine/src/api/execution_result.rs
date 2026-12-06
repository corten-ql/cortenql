use std::fmt;

use futures_util::stream::BoxStream;
use serde_json::Value;
use viaduct_errors::throwable::Throwable;

use crate::api::graph_ql_error::{errors_to_json, GraphQLError};
use crate::api::result_path::ResultPath;
use crate::api::JsonMap;

/// A complete result, the counterpart of graphql-java's `ExecutionResult`.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ExecutionResult {
    pub data: Option<JsonMap>,
    /// Whether the response has a `data` entry. It has none if execution never started.
    pub is_data_present: bool,
    pub errors: Vec<GraphQLError>,
    pub extensions: Option<JsonMap>,
}
impl ExecutionResult {
    pub fn new(data: Option<JsonMap>, errors: Vec<GraphQLError>) -> Self {
        Self { data, is_data_present: true, errors, extensions: None }
    }
    /// The result of an operation that did not start.
    pub fn from_errors(errors: Vec<GraphQLError>) -> Self {
        Self { errors, ..Self::default() }
    }
    /// The response to the client.
    pub fn to_specification(&self) -> JsonMap {
        let mut result = JsonMap::new();
        insert_errors(&mut result, &self.errors);
        if self.is_data_present {
            result.insert("data".into(), self.data.clone().map_or(Value::Null, Value::Object));
        }
        if let Some(extensions) = &self.extensions {
            result.insert("extensions".into(), extensions.clone().into());
        }
        result
    }
}

/// What executing an operation gives.
#[derive(Debug)]
pub enum EngineExecutionResult {
    Complete(ExecutionResult),
    Incremental(IncrementalExecutionResult),
}
impl EngineExecutionResult {
    /// The complete result, or the first part of an incremental one.
    pub fn result(&self) -> &ExecutionResult {
        match self {
            Self::Complete(result) => result,
            Self::Incremental(incremental) => &incremental.initial_result,
        }
    }
    pub fn to_specification(&self) -> JsonMap {
        match self {
            Self::Complete(result) => result.to_specification(),
            Self::Incremental(incremental) => incremental.to_specification(),
        }
    }
}

/// The initial result of an operation, and a stream of the rest.
///
/// This is the format that identifies deferred work by id, described in commit 045e19363c2b55f of
/// <https://github.com/graphql/graphql-spec/pull/1110>.
///
/// Dropping this, or the stream from [`into_updates`](Self::into_updates), must release the
/// remaining execution, so an implementation ties the execution to the stream. Upstream has a
/// separate `cancel` method for that.
pub struct IncrementalExecutionResult {
    pub initial_result: ExecutionResult,
    pub pending: Vec<PendingEntry>,
    pub has_next: bool,
    updates: UpdateStream,
}

/// The later payloads. An error means that the execution failed or was cancelled.
pub type UpdateStream = BoxStream<'static, Result<IncrementalUpdate, Throwable>>;

impl IncrementalExecutionResult {
    pub fn new(
        initial_result: ExecutionResult,
        pending: Vec<PendingEntry>,
        has_next: bool,
        updates: UpdateStream,
    ) -> Self {
        Self { initial_result, pending, has_next, updates }
    }
    pub fn into_updates(self) -> UpdateStream {
        self.updates
    }
    /// The first payload for the client.
    pub fn to_specification(&self) -> JsonMap {
        let mut result = self.initial_result.to_specification();
        result.insert("pending".into(), to_json(&self.pending, PendingEntry::to_specification));
        result.insert("hasNext".into(), self.has_next.into());
        result
    }
}
impl fmt::Debug for IncrementalExecutionResult {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("IncrementalExecutionResult")
            .field("initial_result", &self.initial_result)
            .field("pending", &self.pending)
            .field("has_next", &self.has_next)
            .finish_non_exhaustive()
    }
}

/// A later payload.
#[derive(Debug, Clone, PartialEq)]
pub struct IncrementalUpdate {
    pub has_next: bool,
    pub incremental: Vec<IncrementalEntry>,
    pub completed: Vec<CompletedEntry>,
    pub pending: Vec<PendingEntry>,
}
impl IncrementalUpdate {
    pub fn to_specification(&self) -> JsonMap {
        let mut result = JsonMap::new();
        result.insert("hasNext".into(), self.has_next.into());
        if !self.pending.is_empty() {
            result.insert("pending".into(), to_json(&self.pending, PendingEntry::to_specification));
        }
        if !self.incremental.is_empty() {
            result.insert("incremental".into(), to_json(&self.incremental, IncrementalEntry::to_specification));
        }
        if !self.completed.is_empty() {
            result.insert("completed".into(), to_json(&self.completed, CompletedEntry::to_specification));
        }
        result
    }
}

/// Announces incremental work at a path in the response.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PendingEntry {
    pub id: String,
    pub path: ResultPath,
    pub label: Option<String>,
}
impl PendingEntry {
    pub fn to_specification(&self) -> JsonMap {
        let mut result = with_id(&self.id);
        result.insert("path".into(), self.path.to_json());
        if let Some(label) = &self.label {
            result.insert("label".into(), label.as_str().into());
        }
        result
    }
}

/// Data for work that was announced earlier.
#[derive(Debug, Clone, PartialEq)]
pub enum IncrementalEntry {
    /// More fields of an object, for deferred selections.
    Object { id: String, data: JsonMap, errors: Vec<GraphQLError>, sub_path: Option<ResultPath> },
}
impl IncrementalEntry {
    pub fn id(&self) -> &str {
        let Self::Object { id, .. } = self;
        id
    }
    pub fn errors(&self) -> &[GraphQLError] {
        let Self::Object { errors, .. } = self;
        errors
    }
    pub fn to_specification(&self) -> JsonMap {
        let Self::Object { id, data, errors, sub_path } = self;
        let mut result = with_id(id);
        result.insert("data".into(), data.clone().into());
        insert_errors(&mut result, errors);
        if let Some(sub_path) = sub_path {
            result.insert("subPath".into(), sub_path.to_json());
        }
        result
    }
}

/// Ends incremental work. With errors, its data could not be delivered.
#[derive(Debug, Clone, PartialEq)]
pub struct CompletedEntry {
    pub id: String,
    pub errors: Vec<GraphQLError>,
}
impl CompletedEntry {
    pub fn to_specification(&self) -> JsonMap {
        let mut result = with_id(&self.id);
        insert_errors(&mut result, &self.errors);
        result
    }
}

fn with_id(id: &str) -> JsonMap {
    JsonMap::from_iter([("id".to_owned(), Value::from(id))])
}

fn insert_errors(result: &mut JsonMap, errors: &[GraphQLError]) {
    if !errors.is_empty() {
        result.insert("errors".into(), errors_to_json(errors));
    }
}

fn to_json<T>(entries: &[T], to_specification: impl Fn(&T) -> JsonMap) -> Value {
    entries.iter().map(|entry| Value::Object(to_specification(entry))).collect()
}
