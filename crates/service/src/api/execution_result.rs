//! The payloads produced by executing an operation.
//!
//! These are traits because the response format holds details, such as error classifications,
//! that the accessors do not expose. The engine's own results supply both.
use std::sync::Arc;

use serde_json::{Map, Value};
use viaduct_engine::api::resolver_error::{GraphQLError, PathSegment};

/// One payload of a result. [`StandardResult`] is complete. Incremental results start with an
/// [`InitialResult`], followed by [`UpdateResult`]s. Errors are sorted by path, then by message.
#[derive(Clone)]
pub enum ExecutionResult {
    Standard(Arc<dyn StandardResult>),
    Initial(Arc<dyn InitialResult>),
    Update(Arc<dyn UpdateResult>),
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
pub trait StandardResult: Send + Sync {
    /// The data by response name. `None` if it is absent or execution failed at the root. See
    /// [`is_data_present`](Self::is_data_present) to tell these apart.
    fn data(&self) -> Option<&Map<String, Value>>;
    /// Errors from parsing, validation or execution.
    fn errors(&self) -> &[GraphQLError];
    /// Whether the response has a `data` field, even if that is null.
    fn is_data_present(&self) -> bool;
    fn extensions(&self) -> Option<&Map<String, Value>>;
    fn to_specification(&self) -> Map<String, Value>;
}

/// The first payload of a result that is delivered incrementally.
pub trait InitialResult: Send + Sync {
    /// The data available at first. `None` if execution failed at the root.
    fn data(&self) -> Option<&Map<String, Value>>;
    fn errors(&self) -> &[GraphQLError];
    fn extensions(&self) -> Option<&Map<String, Value>>;
    /// Whether more payloads follow.
    fn has_next(&self) -> bool;
    /// Deferred work announced by this payload.
    fn pending(&self) -> &[Arc<dyn PendingEntry>];
    fn to_specification(&self) -> Map<String, Value>;
}

/// A later payload. Its entries refer to work announced earlier, and it can announce more.
pub trait UpdateResult: Send + Sync {
    /// Whether more payloads follow; false marks the last one.
    fn has_next(&self) -> bool;
    /// Data for work that was announced earlier.
    fn incremental(&self) -> &[IncrementalEntry];
    /// Work that has finished, including work that failed.
    fn completed(&self) -> &[Arc<dyn CompletedEntry>];
    /// Newly announced work.
    fn pending(&self) -> &[Arc<dyn PendingEntry>];
    fn to_specification(&self) -> Map<String, Value>;
}

/// Deferred work at a response path.
pub trait PendingEntry: Send + Sync {
    /// Later entries of this operation use this to refer to the work.
    fn id(&self) -> &str;
    fn path(&self) -> &[PathSegment];
    /// The label given to `@defer`.
    fn label(&self) -> Option<&str>;
    fn to_specification(&self) -> Map<String, Value>;
}

/// Data delivered for work that was announced earlier.
#[derive(Clone)]
pub enum IncrementalEntry {
    Object(Arc<dyn ObjectIncrementalEntry>),
}
impl IncrementalEntry {
    /// The id of the [`PendingEntry`] that this data belongs to.
    pub fn id(&self) -> &str {
        match self {
            Self::Object(entry) => entry.id(),
        }
    }
    pub fn errors(&self) -> &[GraphQLError] {
        match self {
            Self::Object(entry) => entry.errors(),
        }
    }
    pub fn to_specification(&self) -> Map<String, Value> {
        match self {
            Self::Object(entry) => entry.to_specification(),
        }
    }
}

/// More fields of an object, from deferred selections.
pub trait ObjectIncrementalEntry: Send + Sync {
    fn id(&self) -> &str;
    fn errors(&self) -> &[GraphQLError];
    /// The fields to merge into the result.
    fn data(&self) -> &Map<String, Value>;
    /// Where to merge the data, relative to the pending path. `None` means at that path.
    fn sub_path(&self) -> Option<&[PathSegment]>;
    fn to_specification(&self) -> Map<String, Value>;
}

/// Work that has finished.
pub trait CompletedEntry: Send + Sync {
    fn id(&self) -> &str;
    /// Errors that prevented delivery. Empty if there were none.
    fn errors(&self) -> &[GraphQLError];
    fn to_specification(&self) -> Map<String, Value>;
}
