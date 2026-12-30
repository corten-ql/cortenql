//! The payloads produced by executing an operation.
//!
//! The errors here are those that a service can read. The response format also holds details that these leave
//! out, such as error classifications, so each payload keeps the result of the engine that it was made from.
use std::fmt;
use std::future::ready;

use cortenql_engine::api::resolver_error::{GraphQLError, PathSegment};
use cortenql_engine::api::{execution_result as engine, graphql_error as engine_error};
use cortenql_errors::error::Error;
use futures_util::stream::{self, BoxStream, StreamExt};
use serde_json::{Map, Value};

use crate::execution_result::standard_result;

/// What [`CortenQL::execute`](crate::cortenql::CortenQL::execute) gives.
///
/// It is complete, unless the input allows a
/// [partial response](cortenql_engine::api::execution_input::Builder::partial_response) and the operation defers a part
/// of it with `@defer`. Then it has what is not deferred, and [`into_payloads`](Self::into_payloads) gives the rest.
/// Dropping it cancels what is left of the execution.
///
/// If the input allows a partial response, a subscription gives a result, too. It [has no data
/// itself](Self::is_subscription), and `into_payloads` gives a complete result for each event.
pub struct OperationResult {
    kind: Kind,
}
enum Kind {
    Complete(StandardResult),
    Partial(InitialResult, Payloads),
    /// The answer for a server that does not look for a subscription, and the result of each event.
    Subscription(StandardResult, Payloads),
}
type Payloads = BoxStream<'static, Result<ExecutionResult, Error>>;

impl OperationResult {
    pub(crate) fn complete(result: StandardResult) -> Self {
        Self { kind: Kind::Complete(result) }
    }
    pub(crate) fn partial(initial: InitialResult, updates: Payloads) -> Self {
        Self { kind: Kind::Partial(initial, updates) }
    }
    pub(crate) fn subscription(events: Payloads) -> Self {
        let message = "This is a subscription, and this server only sends one result";
        let error = engine_error::GraphQLError::new(message);
        let result = standard_result(engine::ExecutionResult::from_errors(vec![error]));
        Self { kind: Kind::Subscription(result, events) }
    }

    /// Whether this is only the first part, and more follows.
    pub fn is_partial(&self) -> bool {
        matches!(self.kind, Kind::Partial(..))
    }
    /// Whether this is a subscription that has started. Its events come from [`into_payloads`](Self::into_payloads).
    /// A server that does not call that sends an error, since that is what everything else here gives for it.
    ///
    /// A subscription that cannot start is a complete result with the errors.
    pub fn is_subscription(&self) -> bool {
        matches!(self.kind, Kind::Subscription(..))
    }
    /// All parts in the order to send them, each as soon as it is ready. The first is this result, and a complete
    /// result is the only one.
    ///
    /// For a subscription, this is a complete result for each event, and it may never end. An event is only taken from
    /// the resolver when the result of the one before it was taken from here.
    ///
    /// An `Err` means that the engine itself failed after the first part, and is the last one.
    pub fn into_payloads(self) -> BoxStream<'static, Result<ExecutionResult, Error>> {
        let first = |result| stream::once(ready(Ok(result)));
        match self.kind {
            Kind::Complete(result) => first(ExecutionResult::Standard(result)).boxed(),
            Kind::Partial(initial, updates) => first(ExecutionResult::Initial(initial)).chain(updates).boxed(),
            Kind::Subscription(_, events) => events,
        }
    }

    /// The data by response name. `None` if it is absent or execution failed at the root. See
    /// [`is_data_present`](Self::is_data_present) to tell these apart.
    pub fn data(&self) -> Option<&Map<String, Value>> {
        match &self.kind {
            Kind::Complete(result) | Kind::Subscription(result, _) => result.data(),
            Kind::Partial(result, _) => result.data(),
        }
    }
    /// Errors from parsing, validation or execution.
    pub fn errors(&self) -> &[GraphQLError] {
        match &self.kind {
            Kind::Complete(result) | Kind::Subscription(result, _) => result.errors(),
            Kind::Partial(result, _) => result.errors(),
        }
    }
    /// Whether the response has a `data` field, even if that is null.
    pub fn is_data_present(&self) -> bool {
        match &self.kind {
            Kind::Complete(result) | Kind::Subscription(result, _) => result.is_data_present(),
            Kind::Partial(result, _) => result.result.is_data_present,
        }
    }
    /// The `extensions` of the response, if there are any.
    pub fn extensions(&self) -> Option<&Map<String, Value>> {
        match &self.kind {
            Kind::Complete(result) | Kind::Subscription(result, _) => result.extensions(),
            Kind::Partial(result, _) => result.extensions(),
        }
    }
    /// The GraphQL response format: `data` if present, and `errors` and `extensions` if there are any. The first part
    /// of a partial result also has `pending` and `hasNext`.
    pub fn to_specification(&self) -> Map<String, Value> {
        match &self.kind {
            Kind::Complete(result) | Kind::Subscription(result, _) => result.to_specification(),
            Kind::Partial(result, _) => result.to_specification(),
        }
    }
    /// Like [`to_specification`](Self::to_specification), but moves the data into the response and does not copy it. For
    /// a server, which needs the result only once.
    pub fn into_specification(self) -> Map<String, Value> {
        match self.kind {
            Kind::Complete(result) | Kind::Subscription(result, _) => result.result.into_specification(),
            Kind::Partial(result, _) => result.specification,
        }
    }
}
impl fmt::Debug for OperationResult {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.kind {
            Kind::Complete(result) => f.debug_tuple("Complete").field(result).finish(),
            Kind::Partial(result, _) => f.debug_tuple("Partial").field(result).finish_non_exhaustive(),
            Kind::Subscription(..) => f.debug_struct("Subscription").finish_non_exhaustive(),
        }
    }
}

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
    /// Like [`to_specification`](Self::to_specification), but moves the data of a complete or first payload into the
    /// response and does not copy it.
    pub fn into_specification(self) -> Map<String, Value> {
        match self {
            Self::Standard(result) => result.result.into_specification(),
            Self::Initial(result) => result.specification,
            Self::Update(result) => result.to_specification(),
        }
    }
    /// Whether more payloads follow this one.
    pub fn has_next(&self) -> bool {
        match self {
            Self::Standard(_) => false,
            Self::Initial(result) => result.has_next(),
            Self::Update(result) => result.has_next(),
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
