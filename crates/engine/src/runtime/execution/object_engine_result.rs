//! Stores the results of fields while a query runs.
//!
//! An `ObjectEngineResult` has one cell per field of an object, found by a `Key` of name, alias and
//! arguments. A cell has two slots: the raw value that was fetched and the result of the access check.
//! `field_resolver` writes the cells, each at most once. `field_completer` and the object data that
//! resolvers read (`object_data::sync`) read them. Nested objects are `ObjectEngineResult`s inside the
//! raw value of a field, so the results of an operation form a graph below the root result.
use std::collections::HashMap;
use std::fmt;
use std::sync::{Arc, Mutex, PoisonError};

use apollo_compiler::Name;
use viaduct_errors::throwable::{IllegalStateException, Throwable, ViaductException};

use crate::api::checker_result::{CheckerResult, CheckerResultContext};
use crate::api::engine_object_data::GraphQLObjectType;
use crate::api::engine_selection_set::FieldDirectives;
use crate::api::JsonMap;
use crate::deferred::deferred::{CompletableDeferred, Outcome};
use crate::runtime::cell::{Cell, SlotSetter};
use crate::runtime::execution::field_resolution_result::{EngineResult, FieldErrorsException, FieldResolutionResult};
use crate::runtime::mat::MatSource;
use crate::runtime::value::Value;

/// Identifies a field of an object: its name, alias and coerced arguments. Cheap to clone.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Key {
    name: Name,
    alias: Option<Name>,
    arguments: Arc<JsonMap>,
}
impl Key {
    /// Fields are merged by response key, so an alias that repeats the name makes no difference.
    pub fn new(name: Name, alias: Option<Name>, arguments: impl Into<Arc<JsonMap>>) -> Self {
        let alias = alias.filter(|alias| *alias != name);
        Self { name, alias, arguments: arguments.into() }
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

impl fmt::Display for Key {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let alias = self.alias.as_ref().map_or("null", |alias| alias.as_str());
        let arguments: Vec<_> = self.arguments.iter().map(|(name, value)| format!("{name}={value}")).collect();
        write!(f, "Key(name='{}', alias='{alias}', arguments={})", self.name, arguments.join(", "))
    }
}

/// The slot for the value that was fetched.
pub const RAW_VALUE_SLOT: usize = 0;
/// The slot for the result of the access check.
pub const ACCESS_CHECK_SLOT: usize = 1;
/// The number of slots in the cell of a field.
const SLOT_COUNT: usize = 2;

/// What a slot of a field holds.
#[derive(Debug, Clone)]
pub enum SlotValue {
    /// No access check, or a field of an object that turned out to be null.
    Null,
    /// The fetched value of the field, in the raw value slot.
    Raw(Arc<FieldResolutionResult>),
    /// The result of the access check, in the access check slot.
    Checker(CheckerResult),
}
/// The cell of a field or of a list item, with a raw value slot and an access check slot.
pub type FieldCell = Cell<SlotValue>;

/// A cell for a field or a list item that nobody has written yet.
pub fn new_cell() -> FieldCell {
    Cell::new(SLOT_COUNT).expect("the number of slots is allowed")
}
/// A cell whose slots `block` sets right away. Fails if `block` fails.
pub fn new_cell_with(block: impl FnOnce(&mut SlotSetter<SlotValue>) -> Outcome<()>) -> Outcome<FieldCell> {
    Cell::with_values(SLOT_COUNT, block)
}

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
    /// How missing fields of the object can be fetched, for objects of selective resolvers.
    mat_source: Option<Arc<MatSource>>,
    /// The cells of the fields that were asked for so far.
    cells: Mutex<HashMap<Key, FieldCell>>,
    /// Completed when a pending object is resolved; already completed for other objects.
    lazy_resolution_state: CompletableDeferred<LazyResolutionResult>,
    /// Completed when all fields of the object are fetched.
    field_resolution_state: CompletableDeferred<()>,
}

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
    pub fn new(object_type: GraphQLObjectType, mat_source: Option<Arc<MatSource>>) -> Self {
        let result = Self::new_pending(object_type, mat_source);
        result.0.lazy_resolution_state.complete(LazyResolutionResult::Value);
        result
    }

    /// An object that is yet to be resolved. One of `resolve_to_value`, `resolve_to_null` and
    /// `resolve_exceptionally` has to be called for it.
    pub fn new_pending(object_type: GraphQLObjectType, mat_source: Option<Arc<MatSource>>) -> Self {
        Self(Arc::new(Inner {
            object_type,
            mat_source,
            cells: Mutex::default(),
            lazy_resolution_state: CompletableDeferred::new(None),
            field_resolution_state: CompletableDeferred::new(None),
        }))
    }

    /// The concrete type of the object.
    pub fn object_type(&self) -> &GraphQLObjectType {
        &self.0.object_type
    }
    /// How missing fields of this object can be fetched, if it has such a source.
    pub fn mat_source(&self) -> Option<&Arc<MatSource>> {
        self.0.mat_source.as_ref()
    }
    /// Whether both are the same object, and not just equal ones.
    pub fn same(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }

    /// Completed when all fields of this object are fetched, though maybe not those of nested
    /// objects. Completion starts after that, so it finds synchronous values in the cells.
    pub fn field_resolution_state(&self) -> &CompletableDeferred<()> {
        &self.0.field_resolution_state
    }
    /// Completed when a pending object is resolved.
    pub fn lazy_resolution_state(&self) -> &CompletableDeferred<LazyResolutionResult> {
        &self.0.lazy_resolution_state
    }

    /// Waits for a slot of a field. The value has not been completed, so it can have nulls that do
    /// not conform to the schema.
    pub async fn fetch(&self, key: &Key, slot: usize) -> Outcome<SlotValue> {
        self.get_value(key, slot)?.wait().await
    }

    /// A slot of a field, ready or pending. If the object is known to have failed, gives that failure;
    /// if it is known to be null, gives `SlotValue::Null`. While the object is pending, gives the slot
    /// as it is.
    pub fn get_value(&self, key: &Key, slot: usize) -> Outcome<Value<SlotValue>> {
        // The state can still change after this check, but only while fields are being resolved.
        // Completion waits for it first.
        match self.0.lazy_resolution_state.get_completed() {
            Some(Err(failure)) => Ok(Value::Failed(failure)),
            Some(Ok(LazyResolutionResult::Null)) => Ok(Value::Sync(SlotValue::Null)),
            Some(Ok(LazyResolutionResult::Value)) | None => self.cell_optimistically(key).get_value(slot),
        }
    }

    /// Lets `block` set the slots of a field, unless that was done before. Gives the raw value.
    pub fn compute_if_absent(
        &self,
        key: &Key,
        block: impl FnOnce(&mut SlotSetter<SlotValue>) -> Outcome<()>,
    ) -> Outcome<Value<SlotValue>> {
        self.cell_optimistically(key).compute_if_absent(block)?.get_value(RAW_VALUE_SLOT)
    }

    /// The cell of a field, even if this object failed or is null. Use [`fetch`](Self::fetch) or
    /// [`get_value`](Self::get_value) for results that are visible after that is known.
    pub fn cell_optimistically(&self, key: &Key) -> FieldCell {
        let mut cells = self.0.cells.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(cell) = cells.get(key) {
            return cell.clone();
        }
        cells.entry(key.clone()).or_insert_with(new_cell).clone()
    }

    /// Forgets the fields of this object and of all objects below it, and what was materialized for them.
    /// Such an object can contain itself, in which case nothing else frees it.
    pub fn clear(&self) {
        let mut objects = vec![self.clone()];
        while let Some(object) = objects.pop() {
            if let Some(source) = object.mat_source() {
                source.clear();
            }
            let cells = std::mem::take(&mut *object.0.cells.lock().unwrap_or_else(PoisonError::into_inner));
            let mut cells: Vec<_> = cells.into_values().collect();
            while let Some(cell) = cells.pop() {
                let raw = cell.get_value(RAW_VALUE_SLOT).and_then(|raw| raw.get_completed());
                let Ok(SlotValue::Raw(result)) = raw else { continue };
                match &result.engine_result {
                    EngineResult::Object(nested) => objects.push(nested.clone()),
                    EngineResult::List(items) => cells.extend(items.iter().cloned()),
                    EngineResult::Null | EngineResult::Leaf(_) => {}
                }
            }
        }
    }

    /// Waits until this object is resolved and gives its failure, if any.
    pub async fn resolved_exception(&self) -> Option<Throwable> {
        self.0.lazy_resolution_state.deferred().await.err()
    }

    /// Fails if this object is still pending or if it failed.
    pub fn is_resolved_to_null(&self) -> Outcome<bool> {
        let state = self.0.lazy_resolution_state.get_completed().unwrap_or_else(|| {
            let message = "Cannot call isResolvedToNull before resolution completes";
            Err(IllegalStateException(message.into()).into())
        });
        Ok(state? == LazyResolutionResult::Null)
    }

    /// Fails if this object is resolved, unless it is with the same failure.
    pub fn resolve_exceptionally(&self, failure: Throwable) -> Outcome<()> {
        if self.0.lazy_resolution_state.complete_exceptionally(failure.clone()) {
            return Ok(());
        }
        match self.0.lazy_resolution_state.failure() {
            Some(current) if current == failure => Ok(()),
            cause => Err(AlreadyResolvedException { message: "Invariant: already resolved", cause }.into()),
        }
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
        if state.complete(result) {
            return Ok(());
        }
        let (message, cause) = match state.get_completed() {
            Some(Ok(current)) if current == result => return Ok(()),
            Some(Err(failure)) => ("Invariant: already resolved exceptionally", Some(failure)),
            _ => (conflict, None),
        };
        Err(AlreadyResolvedException { message, cause }.into())
    }

    /// Reads a field for a resolver, waiting for its value and its access check. Errors of the field
    /// come before those of its access check, and the check decides whether its error counts for
    /// resolvers. `field_directives` are the directives on the selection that the resolver reads.
    pub async fn fetch_for_resolver(
        &self,
        key: &Key,
        field_directives: Option<Arc<dyn FieldDirectives>>,
    ) -> Outcome<Arc<FieldResolutionResult>> {
        let SlotValue::Raw(result) = self.fetch(key, RAW_VALUE_SLOT).await? else {
            let message = format!("Expected raw slot for `{key:?}` to contain a FieldResolutionResult");
            return Err(IllegalStateException(message).into());
        };
        if !result.errors.is_empty() {
            return Err(FieldErrorsException { errors: result.errors.clone() }.into());
        }
        match resolver_checker_failure(&self.fetch(key, ACCESS_CHECK_SLOT).await?, field_directives) {
            Some(failure) => Err(failure),
            None => Ok(result),
        }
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
        other @ SlotValue::Raw(_) => {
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
impl ViaductException for AlreadyResolvedException {
    fn throwable_cause(&self) -> Option<&Throwable> {
        self.cause.as_ref()
    }
}
