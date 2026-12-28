//! Stores the results of fields while a query runs.
//!
//! An `ObjectEngineResult` has one cell per field of an object, found by a `Key` of name, alias and
//! arguments. A cell has two slots: the raw value that was fetched and the result of the access check.
//! `field_resolver` writes the cells, each at most once. `field_completer` and the object data that
//! resolvers read (`object_data::sync`) read them. Nested objects are `ObjectEngineResult`s inside the
//! raw value of a field, so the results of an operation form a graph below the root result.
use std::collections::HashMap;
use std::fmt;
use std::hash::{Hash, Hasher};
use std::sync::{Arc, Mutex, PoisonError};

use apollo_compiler::Name;
use cortenql_errors::throwable::{CortenQLException, IllegalStateException, Throwable};
use serde_json::Value as JsonValue;
use tokio::sync::SetOnce;

use crate::api::checker_result::{CheckerResult, CheckerResultContext};
use crate::api::engine_object_data::{EngineObjectData, GraphQLObjectType};
use crate::api::engine_selection_set::FieldDirectives;
use crate::api::JsonMap;
use crate::runtime::cell::Cell;
pub use crate::runtime::cell::{ACCESS_CHECK_SLOT, RAW_VALUE_SLOT};
use crate::runtime::execution::field_resolution_result::{FieldErrorsException, FieldResolutionResult};
use crate::runtime::value::{Outcome, Value};

/// Identifies a field of an object: its name, alias and coerced arguments, and whether the value is refused to the client.
/// Cheap to clone.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Key {
    name: Name,
    alias: Option<Name>,
    arguments: Arc<JsonMap>,
    is_hidden: bool,
}
impl Key {
    /// Fields are merged by response key, so an alias that repeats the name makes no difference.
    pub fn new(name: Name, alias: Option<Name>, arguments: impl Into<Arc<JsonMap>>) -> Self {
        let alias = alias.filter(|alias| *alias != name);
        Self { name, alias, arguments: arguments.into(), is_hidden: false }
    }
    /// The key for a client that must not see the value. What it gets instead has a cell of its own, so that a resolver
    /// that requires the same field still gets the value.
    pub fn hidden(self) -> Self {
        Self { is_hidden: true, ..self }
    }
    /// The name of the field in the schema.
    pub fn name(&self) -> &Name {
        &self.name
    }
    /// The alias of the selection, if it has one that differs from the name.
    pub fn alias(&self) -> Option<&Name> {
        self.alias.as_ref()
    }
    /// The coerced arguments of the selection.
    pub fn arguments(&self) -> &Arc<JsonMap> {
        &self.arguments
    }
    /// The key of the field in the response: the alias, or else the name.
    pub fn response_key(&self) -> &Name {
        self.alias.as_ref().unwrap_or(&self.name)
    }
}

/// How many bytes and values of the arguments are hashed. Thousands of objects can have a field with megabytes of them.
const MAX_HASHED: usize = 1024;

/// Hashes the start of large arguments, and how long they are. Keys with the same start are then compared.
impl Hash for Key {
    fn hash<H: Hasher>(&self, state: &mut H) {
        (&self.name, &self.alias, self.is_hidden).hash(state);
        hash_fields(&self.arguments, &mut MAX_HASHED.clone(), state);
    }
}
fn hash_fields<H: Hasher>(fields: &JsonMap, left: &mut usize, state: &mut H) {
    fields.len().hash(state);
    // Equal objects can have their fields in another order. Too many are not sorted.
    if fields.len() > *left {
        return;
    }
    let mut fields: Vec<_> = fields.iter().collect();
    fields.sort_unstable_by_key(|(name, _)| *name);
    for (name, value) in fields {
        hash_text(name, left, state);
        hash_value(value, left, state);
    }
}
fn hash_value<H: Hasher>(value: &JsonValue, left: &mut usize, state: &mut H) {
    if *left == 0 {
        return;
    }
    *left -= 1;
    match value {
        JsonValue::Array(items) => {
            items.len().hash(state);
            items.iter().take(*left).for_each(|item| hash_value(item, left, state));
        }
        JsonValue::Object(fields) => hash_fields(fields, left, state),
        JsonValue::String(text) => hash_text(text, left, state),
        JsonValue::Null | JsonValue::Bool(_) | JsonValue::Number(_) => value.hash(state),
    }
}
fn hash_text<H: Hasher>(text: &str, left: &mut usize, state: &mut H) {
    let start = &text.as_bytes()[..text.len().min(*left)];
    (text.len(), start).hash(state);
    *left -= start.len();
}

impl fmt::Display for Key {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let alias = self.alias.as_ref().map_or("null", |alias| alias.as_str());
        let arguments: Vec<_> = self.arguments.iter().map(|(name, value)| format!("{name}={value}")).collect();
        write!(f, "Key(name='{}', alias='{alias}', arguments={})", self.name, arguments.join(", "))
    }
}

/// What a slot of a field holds.
#[derive(Debug, Clone)]
pub enum SlotValue {
    /// No access check, or a field of an object that turned out to be null.
    Null,
    /// The field is not executed, because a mutation before it made the object null. In the raw value slot.
    Skipped,
    /// The fetched value of the field, in the raw value slot.
    Raw(Arc<FieldResolutionResult>),
    /// The result of the access check, in the access check slot.
    Checker(CheckerResult),
}
/// The cell of a field or of a list item, with a raw value slot and an access check slot.
pub type FieldCell = Cell<SlotValue>;

/// The results for one object. Each field is resolved at most once, and can be read before that.
/// Cheap to clone; the clones share their state.
///
/// A resolver can return a reference to an object that is yet to be resolved. The object is then
/// *pending*, and its fields are resolved as if that will succeed. Once the outcome is known it
/// applies to every field that is read from then on. Completion waits for it and drops the results
/// if the object failed or is null.
#[derive(Clone)]
pub struct ObjectEngineResult(Arc<Inner>);

/// The shared state of an `ObjectEngineResult`.
struct Inner {
    object_type: GraphQLObjectType,
    /// The cells of the fields that were asked for so far.
    cells: Mutex<HashMap<Key, FieldCell>>,
    /// What a pending object was resolved to, see [`ObjectEngineResult::data`].
    data: Mutex<Option<Arc<dyn EngineObjectData>>>,
    /// Set when a pending object is resolved; already set for other objects.
    lazy_resolution_state: SetOnce<Outcome<LazyResolutionResult>>,
    /// Set when all fields of the object are fetched.
    field_resolution_state: SetOnce<()>,
    /// What to do when a pending object is resolved.
    when_resolved: Mutex<Vec<WhenResolved>>,
}
type WhenResolved = Box<dyn FnOnce() + Send>;

/// What a pending object resolved to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LazyResolutionResult {
    /// The object exists.
    Value,
    /// There is no such object, so the field with it is null.
    Null,
}

impl ObjectEngineResult {
    /// An object that is resolved.
    pub fn new(object_type: GraphQLObjectType) -> Self {
        Self::with_state(object_type, SetOnce::new_with(Some(Ok(LazyResolutionResult::Value))))
    }

    /// An object that is yet to be resolved. One of `resolve_to_value`, `resolve_to_data`,
    /// `resolve_to_null` and `resolve_exceptionally` has to be called for it.
    pub fn new_pending(object_type: GraphQLObjectType) -> Self {
        Self::with_state(object_type, SetOnce::new())
    }
    fn with_state(
        object_type: GraphQLObjectType,
        lazy_resolution_state: SetOnce<Outcome<LazyResolutionResult>>,
    ) -> Self {
        let (cells, field_resolution_state) = (Mutex::default(), SetOnce::new());
        let data = Mutex::default();
        Self(Arc::new(Inner {
            object_type,
            cells,
            data,
            lazy_resolution_state,
            field_resolution_state,
            when_resolved: Mutex::default(),
        }))
    }

    /// The concrete type of the object.
    pub fn object_type(&self) -> &GraphQLObjectType {
        &self.0.object_type
    }
    /// The data that the fields of this object are read from, if it was resolved with
    /// [`resolve_to_data`](Self::resolve_to_data).
    ///
    /// Several places of a query can have the same reference to a node, and each of them resolves it for its own
    /// selections. This is the data for the selections at this place.
    pub fn data(&self) -> Option<Arc<dyn EngineObjectData>> {
        self.0.data.lock().unwrap_or_else(PoisonError::into_inner).clone()
    }
    /// Whether both are the same object, and not just equal ones.
    pub fn same(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }

    /// Tells this object from all others that exist at the same time.
    pub fn address(&self) -> usize {
        Arc::as_ptr(&self.0) as usize
    }

    /// Ready when all fields of this object are fetched, though maybe not those of nested
    /// objects. Completion starts after that, so it finds ready values in the cells.
    pub fn fields_resolved(&self) -> Value<()> {
        if self.0.field_resolution_state.initialized() {
            return Value::Ready(());
        }
        let object = self.clone();
        Value::pending(async move {
            object.0.field_resolution_state.wait().await;
            Ok(())
        })
    }
    /// Tells that all fields of this object are fetched. Doing so again changes nothing.
    pub fn set_fields_resolved(&self) {
        let _ = self.0.field_resolution_state.set(());
    }
    /// What this object resolved to. Pending as long as the object is.
    pub fn resolution(&self) -> Value<LazyResolutionResult> {
        if let Some(state) = self.0.lazy_resolution_state.get() {
            return Value::from_outcome(state.clone());
        }
        let object = self.clone();
        Value::pending(async move { object.0.lazy_resolution_state.wait().await.clone() })
    }

    /// Calls the function once it is known what this object resolved to, in the task that resolves it.
    pub fn when_resolved(&self, block: impl FnOnce() + Send + 'static) {
        let mut waiting = self.0.when_resolved.lock().unwrap_or_else(PoisonError::into_inner);
        if self.0.lazy_resolution_state.get().is_none() {
            return waiting.push(Box::new(block));
        }
        drop(waiting);
        block();
    }
    /// Sets the state, and tells those who wait. Returns whether it was not set before.
    fn set_resolution(&self, state: Outcome<LazyResolutionResult>) -> bool {
        let waiting = {
            let mut waiting = self.0.when_resolved.lock().unwrap_or_else(PoisonError::into_inner);
            if self.0.lazy_resolution_state.set(state).is_err() {
                return false;
            }
            std::mem::take(&mut *waiting)
        };
        waiting.into_iter().for_each(|block| block());
        true
    }

    /// Waits for a slot of a field. The value has not been completed, so it can have nulls that do
    /// not conform to the schema.
    pub async fn fetch(&self, key: &Key, slot: usize) -> Outcome<SlotValue> {
        self.get_value(key, slot).wait().await
    }

    /// A slot of a field, ready or pending. If the object is known to have failed, gives that failure;
    /// if it is known to be null, gives `SlotValue::Null`. While the object is pending, gives the slot
    /// as it is.
    pub fn get_value(&self, key: &Key, slot: usize) -> Value<SlotValue> {
        // The state can still change after this check, but only while fields are being resolved.
        // Completion waits for it first.
        match self.0.lazy_resolution_state.get() {
            Some(Err(failure)) => Value::Failed(failure.clone()),
            Some(Ok(LazyResolutionResult::Null)) => Value::Ready(SlotValue::Null),
            Some(Ok(LazyResolutionResult::Value)) | None => self.cell_optimistically(key).get_value(slot),
        }
    }

    /// Lets `block` give the slots of a field, unless that was done before. Gives the raw value.
    pub fn compute_if_absent(
        &self,
        key: &Key,
        block: impl FnOnce() -> Outcome<[Value<SlotValue>; 2]>,
    ) -> Outcome<Value<SlotValue>> {
        let cell = self.cell_optimistically(key);
        cell.compute_if_absent(block)?;
        Ok(cell.get_value(RAW_VALUE_SLOT))
    }

    /// The cell of a field, even if this object failed or is null. Use [`fetch`](Self::fetch) or
    /// [`get_value`](Self::get_value) for results that are visible after that is known.
    pub fn cell_optimistically(&self, key: &Key) -> FieldCell {
        let mut cells = self.0.cells.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(cell) = cells.get(key) {
            return cell.clone();
        }
        cells.entry(key.clone()).or_default().clone()
    }

    /// Forgets the fields of this object at the end of the request. The object
    /// can contain itself, in which case nothing else frees it.
    pub fn clear(&self) {
        // Dropping the fields can run code of modules, so not under the lock.
        let cells = std::mem::take(&mut *self.0.cells.lock().unwrap_or_else(PoisonError::into_inner));
        let data = self.0.data.lock().unwrap_or_else(PoisonError::into_inner).take();
        let waiting = std::mem::take(&mut *self.0.when_resolved.lock().unwrap_or_else(PoisonError::into_inner));
        drop((cells, data, waiting));
    }

    /// Waits until this object is resolved and gives its failure, if any.
    pub async fn resolved_exception(&self) -> Option<Throwable> {
        self.0.lazy_resolution_state.wait().await.clone().err()
    }

    /// Fails if this object is still pending or if it failed.
    pub fn is_resolved_to_null(&self) -> Outcome<bool> {
        let state = self.0.lazy_resolution_state.get().cloned().unwrap_or_else(|| {
            let message = "Cannot call isResolvedToNull before resolution completes";
            Err(IllegalStateException(message.into()).into())
        });
        Ok(state? == LazyResolutionResult::Null)
    }

    /// Fails if this object is resolved, unless it is with the same failure.
    pub fn resolve_exceptionally(&self, failure: Throwable) -> Outcome<()> {
        if self.set_resolution(Err(failure.clone())) {
            return Ok(());
        }
        match self.0.lazy_resolution_state.get().and_then(|state| state.clone().err()) {
            Some(current) if current == failure => Ok(()),
            cause => Err(AlreadyResolvedException { message: "Invariant: already resolved", cause }.into()),
        }
    }

    /// Resolves a pending object, and keeps the data that its fields are read from. Fails if this object is resolved
    /// to something else.
    pub fn resolve_to_data(&self, data: Arc<dyn EngineObjectData>) -> Outcome<()> {
        *self.0.data.lock().unwrap_or_else(PoisonError::into_inner) = Some(data);
        self.resolve_to_value()
    }

    /// Fails if this object is resolved to something else.
    pub fn resolve_to_value(&self) -> Outcome<()> {
        self.resolve(LazyResolutionResult::Value, "Invariant: already resolved to null")
    }

    /// The field with this object turned out to be null. Fails if this object is resolved to
    /// something else.
    pub fn resolve_to_null(&self) -> Outcome<()> {
        self.resolve(LazyResolutionResult::Null, "Invariant: already resolved with VALUE")
    }

    /// Resolves a pending object. Resolving again to the same result is allowed. Otherwise fails with
    /// an `AlreadyResolvedException`, with `conflict` as the message unless the object had failed.
    fn resolve(&self, result: LazyResolutionResult, conflict: &'static str) -> Outcome<()> {
        let state = &self.0.lazy_resolution_state;
        if self.set_resolution(Ok(result)) {
            return Ok(());
        }
        let (message, cause) = match state.get() {
            Some(Ok(current)) if *current == result => return Ok(()),
            Some(Err(failure)) => ("Invariant: already resolved exceptionally", Some(failure.clone())),
            _ => (conflict, None),
        };
        Err(AlreadyResolvedException { message, cause }.into())
    }

    /// Reads a field for a resolver, waiting for its value and its access check. The error of the access
    /// check comes before those of the field, and the check decides whether its error counts for
    /// resolvers. `field_directives` are the directives on the selection that the resolver reads.
    pub async fn fetch_for_resolver(
        &self,
        key: &Key,
        field_directives: Option<Arc<dyn FieldDirectives>>,
    ) -> Outcome<Arc<FieldResolutionResult>> {
        let result = self.fetch(key, RAW_VALUE_SLOT).await;
        let check = self.fetch(key, ACCESS_CHECK_SLOT).await?;
        if let Some(failure) = resolver_checker_failure(&check, field_directives) {
            return Err(failure);
        }
        let SlotValue::Raw(result) = result? else {
            let message = format!("Expected raw slot for `{key:?}` to contain a FieldResolutionResult");
            return Err(IllegalStateException(message).into());
        };
        if !result.errors.is_empty() {
            return Err(FieldErrorsException { errors: result.errors.clone() }.into());
        }
        Ok(result)
    }
}

/// The error of an access check, if it counts for a resolver that reads the field. `checker_result` is
/// the value of an access check slot; a raw value there is reported as an illegal state.
pub fn resolver_checker_failure(
    checker_result: &SlotValue,
    field_directives: Option<Arc<dyn FieldDirectives>>,
) -> Option<Throwable> {
    match checker_result {
        SlotValue::Null => None,
        SlotValue::Checker(result) => {
            let error = result.as_error()?;
            error.is_error_for_resolver(&CheckerResultContext { field_directives }).then(|| error.error())
        }
        other @ (SlotValue::Raw(_) | SlotValue::Skipped) => {
            let message = format!("Expected access check slot to contain a CheckerResult, got {other:?}");
            Some(IllegalStateException(message).into())
        }
    }
}

/// Does not show the fields, which may go on for long.
impl fmt::Debug for ObjectEngineResult {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "ObjectEngineResult({})", self.0.object_type.name)
    }
}

/// An object was resolved for the second time. Upstream: an `IllegalStateException` with a cause.
#[derive(Debug, Clone)]
pub struct AlreadyResolvedException {
    message: &'static str,
    /// The failure that the object was resolved with before, if it was one.
    cause: Option<Throwable>,
}
impl fmt::Display for AlreadyResolvedException {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.message)
    }
}
impl std::error::Error for AlreadyResolvedException {}
impl CortenQLException for AlreadyResolvedException {
    fn throwable_cause(&self) -> Option<&Throwable> {
        self.cause.as_ref()
    }
}
