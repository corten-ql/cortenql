//! The results of executing an operation: a complete one, an initial one followed by updates for
//! `@defer`, or one for each event of a subscription. Each type can render itself as the JSON of a GraphQL response.
use std::fmt;
use std::sync::LazyLock;

use cortenql_errors::error::Error;
use futures_util::stream::BoxStream;
use serde_json::Value;

use crate::api::graphql_error::{errors_to_json, GraphQLError};
use crate::api::result_path::ResultPath;
use crate::api::JsonMap;

/// A complete result, the counterpart of graphql-java's `ExecutionResult`.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ExecutionResult {
    /// The data of the operation. `None` gives `null` if `is_data_present`.
    pub data: Option<JsonMap>,
    /// Whether the response has a `data` entry. It has none if execution never started.
    pub is_data_present: bool,
    /// The errors of the request and of its fields. Left out of the response if empty.
    pub errors: Vec<GraphQLError>,
    /// Additional entries for the response. Left out if `None`.
    pub extensions: Option<JsonMap>,
}
impl ExecutionResult {
    /// The result of an operation that was executed, so the response has a `data` entry.
    pub fn new(data: Option<JsonMap>, errors: Vec<GraphQLError>) -> Self {
        Self { data, is_data_present: true, errors, extensions: None }
    }
    /// The result of an operation that did not start.
    pub fn from_errors(errors: Vec<GraphQLError>) -> Self {
        Self { errors, ..Self::default() }
    }
    /// The response to the client.
    pub fn to_specification(&self) -> JsonMap {
        self.clone().into_specification()
    }
    /// The response to the client, without a copy of the data.
    pub fn into_specification(self) -> JsonMap {
        let mut result = JsonMap::new();
        insert_errors(&mut result, &self.errors);
        if self.is_data_present {
            result.insert("data".into(), self.data.map_or(Value::Null, Value::Object));
        }
        if let Some(extensions) = self.extensions {
            result.insert("extensions".into(), extensions.into());
        }
        result
    }
}

/// What executing an operation gives.
pub enum EngineExecutionResult {
    /// Everything at once.
    Complete(ExecutionResult),
    /// An initial result, with the deferred parts in later updates.
    Incremental(IncrementalExecutionResult),
    /// A subscription that started, with a complete result for each event.
    Subscription(SubscriptionResults),
}

/// The results of a subscription, in the order of its events. Dropping the stream ends the subscription.
///
/// An event whose execution fails has errors in its result, like any operation. An `Err` means that the engine itself
/// failed, and is the last one.
pub type SubscriptionResults = BoxStream<'static, Result<ExecutionResult, Error>>;

impl EngineExecutionResult {
    /// The complete result, or the first part of an incremental one. A subscription that started has no data yet.
    pub fn result(&self) -> &ExecutionResult {
        static STARTED: LazyLock<ExecutionResult> = LazyLock::new(|| ExecutionResult::new(None, vec![]));
        match self {
            Self::Complete(result) => result,
            Self::Incremental(incremental) => &incremental.initial_result,
            Self::Subscription(_) => &STARTED,
        }
    }
    /// The response to the client, or the first payload of an incremental one.
    pub fn to_specification(&self) -> JsonMap {
        match self {
            Self::Incremental(incremental) => incremental.to_specification(),
            Self::Complete(_) | Self::Subscription(_) => self.result().to_specification(),
        }
    }
}

impl fmt::Debug for EngineExecutionResult {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Complete(result) => f.debug_tuple("Complete").field(result).finish(),
            Self::Incremental(result) => f.debug_tuple("Incremental").field(result).finish(),
            Self::Subscription(_) => f.write_str("Subscription(..)"),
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
    /// What the client gets first: everything that is not deferred.
    pub initial_result: ExecutionResult,
    /// The deferred work that is still to come.
    pub pending: Vec<PendingEntry>,
    /// Whether updates follow.
    pub has_next: bool,
    updates: UpdateStream,
}

/// The later payloads. An error means that the execution failed or was cancelled.
pub type UpdateStream = BoxStream<'static, Result<IncrementalUpdate, Error>>;

impl IncrementalExecutionResult {
    /// `updates` must end the execution when it is dropped.
    pub fn new(
        initial_result: ExecutionResult,
        pending: Vec<PendingEntry>,
        has_next: bool,
        updates: UpdateStream,
    ) -> Self {
        Self { initial_result, pending, has_next, updates }
    }
    /// The later payloads. Dropping the stream releases the rest of the execution.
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
    /// Whether more updates follow.
    pub has_next: bool,
    /// The data that became available with this update.
    pub incremental: Vec<IncrementalEntry>,
    /// The work that ended with this update.
    pub completed: Vec<CompletedEntry>,
    /// Work that this update announces.
    pub pending: Vec<PendingEntry>,
}
impl IncrementalUpdate {
    /// This payload as it appears in a response. Empty lists are left out.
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
    /// Refers to this work in later entries.
    pub id: String,
    /// Where in the response the data will go.
    pub path: ResultPath,
    /// The `label` argument of the `@defer`, if it has one.
    pub label: Option<String>,
}
impl PendingEntry {
    /// This entry as it appears in a response.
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
    Object {
        /// The id of the pending entry that this data belongs to.
        id: String,
        /// The fields, by response name.
        data: JsonMap,
        /// The errors of the fields in this data.
        errors: Vec<GraphQLError>,
        /// Where the data goes, relative to the path of the pending entry. `None` for that path itself.
        sub_path: Option<ResultPath>,
    },
}
impl IncrementalEntry {
    /// The id of the pending entry that this data belongs to.
    pub fn id(&self) -> &str {
        let Self::Object { id, .. } = self;
        id
    }
    /// The errors of the fields in this data.
    pub fn errors(&self) -> &[GraphQLError] {
        let Self::Object { errors, .. } = self;
        errors
    }
    /// This entry as it appears in a response. Without errors there is no `errors` entry.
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
    /// The id of the pending entry that is done.
    pub id: String,
    /// Why the data could not be delivered. Empty on success.
    pub errors: Vec<GraphQLError>,
}
impl CompletedEntry {
    /// This entry as it appears in a response.
    pub fn to_specification(&self) -> JsonMap {
        let mut result = with_id(&self.id);
        insert_errors(&mut result, &self.errors);
        result
    }
}

/// A response object that has only an `id`.
fn with_id(id: &str) -> JsonMap {
    JsonMap::from_iter([("id".to_owned(), Value::from(id))])
}

/// Adds the `errors` entry, unless there are none.
fn insert_errors(result: &mut JsonMap, errors: &[GraphQLError]) {
    if !errors.is_empty() {
        result.insert("errors".into(), errors_to_json(errors));
    }
}

/// The entries as a JSON list.
fn to_json<T>(entries: &[T], to_specification: impl Fn(&T) -> JsonMap) -> Value {
    entries.iter().map(|entry| Value::Object(to_specification(entry))).collect()
}
