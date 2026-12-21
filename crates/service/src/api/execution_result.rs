//! The payloads produced by executing an operation.
//!
//! The errors here are those that a service can read. The response format also holds details that these leave
//! out, such as error classifications, so each payload keeps the result of the engine that it was made from.
use cortenql_engine::api::execution_result as engine;
use cortenql_engine::api::resolver_error::{GraphQLError, PathSegment};
use serde_json::{Map, Value};

/// One payload of a result. [`StandardResult`] is complete. Incremental results start with an
/// [`InitialResult`], followed by [`UpdateResult`]s. Errors are sorted by path, then by message.
#[derive(Debug, Clone)]
pub enum ExecutionResult {
    /// The complete result of an operation that is not delivered incrementally.
    Standard(StandardResult),
    /// The first payload of an incremental result.
    Initial(InitialResult),
    /// A later payload of an incremental result.
    Update(UpdateResult),
}
impl ExecutionResult {
    /// The GraphQL response format, ready to be sent as JSON.
    pub fn to_specification(&self) -> Map<String, Value> {
        match self {
            Self::Standard(result) => result.to_specification(),
            Self::Initial(result) => result.to_specification(),
            Self::Update(result) => result.to_specification(),
        }
    }
}

/// The complete result of an operation. A nullable field that fails is null in the data and has
/// an entry in the errors. A non-nullable field passes its failure on to the nearest nullable
/// parent, which can make all data null (GraphQL spec 6.4.4).
#[derive(Debug, Clone)]
pub struct StandardResult {
    pub(crate) result: engine::ExecutionResult,
    pub(crate) errors: Vec<GraphQLError>,
}
impl StandardResult {
    /// The data by response name. `None` if it is absent or execution failed at the root. See
    /// [`is_data_present`](Self::is_data_present) to tell these apart.
    pub fn data(&self) -> Option<&Map<String, Value>> {
        self.result.data.as_ref()
    }
    /// Errors from parsing, validation or execution.
    pub fn errors(&self) -> &[GraphQLError] {
        &self.errors
    }
    /// Whether the response has a `data` field, even if that is null.
    pub fn is_data_present(&self) -> bool {
        self.result.is_data_present
    }
    /// The `extensions` of the response, if there are any.
    pub fn extensions(&self) -> Option<&Map<String, Value>> {
        self.result.extensions.as_ref()
    }
    /// The GraphQL response format: `data` if present, and `errors` and `extensions` if there are any.
    pub fn to_specification(&self) -> Map<String, Value> {
        self.result.to_specification()
    }
}

/// The first payload of a result that is delivered incrementally.
#[derive(Debug, Clone)]
pub struct InitialResult {
    pub(crate) result: engine::ExecutionResult,
    pub(crate) errors: Vec<GraphQLError>,
    pub(crate) pending: Vec<PendingEntry>,
    pub(crate) has_next: bool,
    pub(crate) specification: Map<String, Value>,
}
impl InitialResult {
    /// The data available at first. `None` if execution failed at the root.
    pub fn data(&self) -> Option<&Map<String, Value>> {
        self.result.data.as_ref()
    }
    /// Errors of the initial data, sorted by path and then by message.
    pub fn errors(&self) -> &[GraphQLError] {
        &self.errors
    }
    /// The `extensions` of the response, if there are any.
    pub fn extensions(&self) -> Option<&Map<String, Value>> {
        self.result.extensions.as_ref()
    }
    /// Whether more payloads follow.
    pub fn has_next(&self) -> bool {
        self.has_next
    }
    /// Deferred work announced by this payload.
    pub fn pending(&self) -> &[PendingEntry] {
        &self.pending
    }
    /// The response format of an initial payload, with `pending` and `hasNext`.
    pub fn to_specification(&self) -> Map<String, Value> {
        self.specification.clone()
    }
}

/// A later payload. Its entries refer to work announced earlier, and it can announce more.
#[derive(Debug, Clone)]
pub struct UpdateResult {
    pub(crate) update: engine::IncrementalUpdate,
    pub(crate) incremental: Vec<IncrementalEntry>,
    pub(crate) completed: Vec<CompletedEntry>,
    pub(crate) pending: Vec<PendingEntry>,
}
impl UpdateResult {
    /// Whether more payloads follow; false marks the last one.
    pub fn has_next(&self) -> bool {
        self.update.has_next
    }
    /// Data for work that was announced earlier.
    pub fn incremental(&self) -> &[IncrementalEntry] {
        &self.incremental
    }
    /// Work that has finished, including work that failed.
    pub fn completed(&self) -> &[CompletedEntry] {
        &self.completed
    }
    /// Newly announced work.
    pub fn pending(&self) -> &[PendingEntry] {
        &self.pending
    }
    /// The response format of a later payload.
    pub fn to_specification(&self) -> Map<String, Value> {
        self.update.to_specification()
    }
}

/// Deferred work at a response path.
#[derive(Debug, Clone)]
pub struct PendingEntry {
    pub(crate) entry: engine::PendingEntry,
    pub(crate) path: Vec<PathSegment>,
}
impl PendingEntry {
    /// Later entries of this operation use this to refer to the work.
    pub fn id(&self) -> &str {
        &self.entry.id
    }
    /// The response path of the object whose fields are deferred.
    pub fn path(&self) -> &[PathSegment] {
        &self.path
    }
    /// The label given to `@defer`.
    pub fn label(&self) -> Option<&str> {
        self.entry.label.as_deref()
    }
    /// The entry as it appears under `pending` in the response.
    pub fn to_specification(&self) -> Map<String, Value> {
        self.entry.to_specification()
    }
}

/// Data delivered for work that was announced earlier.
#[derive(Debug, Clone)]
pub enum IncrementalEntry {
    /// Fields of an object, from deferred selections.
    Object(ObjectIncrementalEntry),
}
impl IncrementalEntry {
    /// The id of the [`PendingEntry`] that this data belongs to.
    pub fn id(&self) -> &str {
        match self {
            Self::Object(entry) => entry.id(),
        }
    }
    /// Errors of the delivered data, sorted by path and then by message.
    pub fn errors(&self) -> &[GraphQLError] {
        match self {
            Self::Object(entry) => entry.errors(),
        }
    }
    /// The entry as it appears under `incremental` in the response.
    pub fn to_specification(&self) -> Map<String, Value> {
        match self {
            Self::Object(entry) => entry.to_specification(),
        }
    }
}

/// More fields of an object, from deferred selections.
#[derive(Debug, Clone)]
pub struct ObjectIncrementalEntry {
    pub(crate) entry: engine::IncrementalEntry,
    pub(crate) errors: Vec<GraphQLError>,
    pub(crate) sub_path: Option<Vec<PathSegment>>,
}
impl ObjectIncrementalEntry {
    /// The id of the [`PendingEntry`] that this data belongs to.
    pub fn id(&self) -> &str {
        self.entry.id()
    }
    /// Errors of the delivered fields, sorted by path and then by message.
    pub fn errors(&self) -> &[GraphQLError] {
        &self.errors
    }
    /// The fields to merge into the result.
    pub fn data(&self) -> &Map<String, Value> {
        let engine::IncrementalEntry::Object { data, .. } = &self.entry;
        data
    }
    /// Where to merge the data, relative to the pending path. `None` means at that path.
    pub fn sub_path(&self) -> Option<&[PathSegment]> {
        self.sub_path.as_deref()
    }
    /// The entry as it appears under `incremental` in the response.
    pub fn to_specification(&self) -> Map<String, Value> {
        self.entry.to_specification()
    }
}

/// Work that has finished.
#[derive(Debug, Clone)]
pub struct CompletedEntry {
    pub(crate) entry: engine::CompletedEntry,
    pub(crate) errors: Vec<GraphQLError>,
}
impl CompletedEntry {
    /// The id of the [`PendingEntry`] that has finished.
    pub fn id(&self) -> &str {
        &self.entry.id
    }
    /// Errors that prevented delivery. Empty if there were none.
    pub fn errors(&self) -> &[GraphQLError] {
        &self.errors
    }
    /// The entry as it appears under `completed` in the response.
    pub fn to_specification(&self) -> Map<String, Value> {
        self.entry.to_specification()
    }
}
