//! The ledger that the engine uses: the results of one `Mat`, and the requests that are under way.
//!
//! `FieldMat` and `NodeMat` each create one for an object. Reads go through `MatLedger::ensure_coverage`
//! first, and then find their object with `resolve_source`.
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use apollo_compiler::Name;
use futures_util::future::{BoxFuture, FutureExt};
use viaduct_errors::throwable::{IllegalStateException, Throwable};

use super::{materialization_exception, KeyTree, LedgerSource, Mat, MatLedger, MatPath, MatResult, Segment};
use crate::api::engine_execution_context::ExecutionHandle;
use crate::api::engine_object_data::EngineObjectData;
use crate::api::engine_value::EngineValue;
use crate::api::materialized_field_value_reader::{MaterializedFieldValueReader, ReadResult};
use crate::deferred::deferred::{CompletableDeferred, Deferred, Outcome};
use crate::deferred::job::cancellation;
use crate::runtime::execution::object_engine_result::Key;
use crate::runtime::object_data::lazy::as_object_data;

/// An object as a resolver returned it.
type ObjectData = Arc<dyn EngineObjectData>;

/// Keeps the results of one [`Mat`].
///
/// Requests for different fields are materialized at the same time, so each field is asked for once.
/// For fields that are being materialized already, a request waits. A resolver can also return fields
/// that it was not asked for. If several results have a field, the first one counts.
pub struct MatLedgerImpl {
    /// For error messages.
    name: String,
    /// Fetches what is missing.
    mat: Box<dyn Mat>,
    /// Reads the fields on the way to an object.
    field_value_reader: Arc<dyn MaterializedFieldValueReader>,
    /// Never locked while materializing, because that may read from this ledger.
    state: Mutex<State>,
}

/// What the ledger knows. It is cloned to read a snapshot without holding the lock.
#[derive(Default, Clone)]
struct State {
    /// In the order in which they were recorded. The first one that has a field is the one it is read from.
    results: Vec<Recorded>,
    /// Everything the results cover: what they were asked for, and what they were found to contain.
    coverage: KeyTree,
    /// The type of the first object that a result had. Later objects must have the same type.
    root_type: Option<Name>,
    /// The materializations that are running.
    pending: Vec<Arc<Pending>>,
}
/// A result of the mat, and what is known about its content.
#[derive(Clone)]
struct Recorded {
    result: Arc<MatResult>,
    /// What the result has without being asked for, once that is known.
    returned: Option<KeyTree>,
}
/// Fields that are being materialized.
struct Pending {
    requested: KeyTree,
    /// Completes when the result is recorded, or fails with what the materialization failed with.
    done: CompletableDeferred<()>,
}

impl Recorded {
    /// Whether the result can still be asked what it contains beyond its coverage.
    fn needs_inspection(&self) -> bool {
        self.returned.is_none() && self.result.returned_coverage.is_some()
    }
    /// Whether the coverage of the result includes the field of the object at `path`.
    fn was_asked_for(&self, path: &MatPath, key: &Key) -> bool {
        self.result.coverage.subtree_at(path).contains_key(path.terminal_type(), key)
    }
    /// Whether the result was asked for the field or is known to contain it anyway.
    fn has(&self, path: &MatPath, key: &Key) -> bool {
        let returned = self.returned.as_ref();
        self.was_asked_for(path, key)
            || returned.is_some_and(|tree| tree.subtree_at(path).contains_key(path.terminal_type(), key))
    }
}
impl State {
    /// Adds a result and its coverage. The first result with an object sets the root type.
    fn record(&mut self, result: MatResult) {
        self.coverage = self.coverage.plus(&result.coverage);
        if let (None, Ok(Some(source))) = (&self.root_type, &result.source) {
            self.root_type = Some(source.object_type().name.clone());
        }
        self.results.push(Recorded { result: Arc::new(result), returned: None });
    }
    /// The first result that has the field of the object at `path`.
    fn result_for(&self, path: &MatPath, key: &Key) -> Option<Arc<MatResult>> {
        self.results.iter().find(|recorded| recorded.has(path, key)).map(|recorded| recorded.result.clone())
    }
    /// Whether an earlier result might have the field without being asked for it.
    fn needs_inspection(&self, path: &MatPath, key: &Key) -> bool {
        let before = self.results.iter().take_while(|recorded| !recorded.was_asked_for(path, key));
        before.into_iter().any(Recorded::needs_inspection)
    }
}

/// What `ensure_coverage` does next.
enum Action {
    /// Everything requested is covered.
    Complete,
    /// The rest is being materialized by others. Wait for one of them, then look again.
    Wait(Deferred<()>),
    /// A part that nobody materializes yet was reserved for this caller.
    Materialize(Arc<Pending>),
}

impl MatLedgerImpl {
    /// An empty ledger for `mat`. `name` says what is materialized, for error messages.
    pub fn new(name: String, mat: Box<dyn Mat>, field_value_reader: Arc<dyn MaterializedFieldValueReader>) -> Self {
        Self { name, mat, field_value_reader, state: Mutex::default() }
    }

    /// Locks the state. A poisoned lock is used as it is.
    fn state(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Records a result that is there before anything is materialized, and then launches its work.
    ///
    /// Fails with an `IllegalStateException` if the ledger has a result or a pending materialization already.
    pub fn initialize(&self, mut result: MatResult) -> Outcome<()> {
        let launch = result.launch_after_record.take();
        {
            let mut state = self.state();
            self.check_uninitialized(&state)?;
            state.record(result);
        }
        if let Some(launch) = launch {
            launch();
        }
        Ok(())
    }

    /// Materializes the first result, and gives its object, or `None` if it is null.
    ///
    /// Fails if the ledger is not empty, if `requested` is empty, or with the failure of the materialization.
    pub async fn materialize_initial(
        &self,
        requested: &KeyTree,
        selection_handle: &Arc<dyn ExecutionHandle>,
    ) -> Outcome<Option<ObjectData>> {
        let pending = {
            let mut state = self.state();
            self.check_uninitialized(&state)?;
            reserve(&mut state, requested.clone())?
        };
        self.materialize(pending, selection_handle).await?
    }

    /// Fails unless the ledger has neither results nor pending materializations.
    fn check_uninitialized(&self, state: &State) -> Outcome<()> {
        if state.results.is_empty() && state.pending.is_empty() {
            return Ok(());
        }
        Err(illegal_state(format!("Mat ledger for {} is already initialized", self.name)))
    }

    /// Runs the mat for a reserved request and records its result.
    ///
    /// Gives the source of the result. Wakes the requests that wait for it, also if it fails or if
    /// this is dropped. The outer `Err` means that there is no result; the inner one is a recorded failure.
    /// The work of the result is launched after it was recorded and before the waiting requests continue.
    async fn materialize(
        &self,
        pending: Arc<Pending>,
        selection_handle: &Arc<dyn ExecutionHandle>,
    ) -> Outcome<Outcome<Option<ObjectData>>> {
        let mut reservation = Reservation { ledger: self, pending, is_done: false };
        let result = self.mat.materialize(&reservation.pending.requested, selection_handle).await;
        match result {
            Ok(mut result) => {
                let source = result.source.clone();
                let launch = result.launch_after_record.take();
                reservation.finish(Some(result));
                if let Some(launch) = launch {
                    launch();
                }
                reservation.pending.done.complete(());
                Ok(source)
            }
            Err(failure) => {
                reservation.fail(failure.clone());
                Err(failure)
            }
        }
    }

    /// Decides how to go on with a request, under the lock.
    ///
    /// What is neither covered nor pending is reserved for the caller. This way two requests never materialize
    /// the same field, and a request only waits for fields that somebody else is fetching.
    fn next_action(&self, requested: &KeyTree) -> Outcome<Action> {
        let mut state = self.state();
        let missing = requested.minus(&state.coverage);
        if missing.is_empty() {
            return Ok(Action::Complete);
        }
        let unreserved = state.pending.iter().fold(missing.clone(), |rest, pending| rest.minus(&pending.requested));
        if !unreserved.is_empty() {
            return reserve(&mut state, unreserved).map(Action::Materialize);
        }
        let overlapping = state.pending.iter().find(|pending| missing.minus(&pending.requested) != missing);
        let overlapping = overlapping.ok_or_else(|| illegal_state("Required value was null.".into()))?;
        Ok(Action::Wait(overlapping.done.deferred()))
    }

    /// Finds out what the results have without being asked for, and adds it to the coverage. Each result is
    /// asked once. A failure counts as nothing, so that a broken field does not affect others; only a
    /// cancellation is returned.
    async fn inspect_returned_coverage(&self) -> Outcome<()> {
        let results: Vec<_> = self.state().results.iter().filter(|r| r.needs_inspection()).cloned().collect();
        for Recorded { result, .. } in results {
            let Some(returned_coverage) = &result.returned_coverage else { continue };
            let returned = match returned_coverage().await {
                Ok(returned) => returned,
                Err(failure) if failure.is_cancellation() => return Err(failure),
                Err(_) => KeyTree::empty(),
            };
            let state = &mut *self.state();
            let recorded = state.results.iter_mut().find(|recorded| Arc::ptr_eq(&recorded.result, &result));
            if let Some(recorded) = recorded.filter(|recorded| recorded.needs_inspection()) {
                state.coverage = state.coverage.plus(&returned);
                recorded.returned = Some(returned);
            }
        }
        Ok(())
    }

    /// The type that the object at the root must have. Fails if the path starts at another type.
    fn expected_root_type(&self, state: &State, path: &MatPath) -> Outcome<Name> {
        let expected = state.root_type.as_ref().unwrap_or(&path.root_type);
        self.check_type(&path.root_type, expected)?;
        Ok(expected.clone())
    }
    /// Fails with a "diverged" exception unless the types are equal.
    fn check_type(&self, actual: &Name, expected: &Name) -> Outcome<()> {
        if actual == expected {
            return Ok(());
        }
        Err(self.diverged(&format!("expected object of type `{expected}`, found `{actual}`")))
    }
    /// The exception for a result that does not look like the ones before it.
    fn diverged(&self, message: &str) -> Throwable {
        materialization_exception(format!("mat result of {} diverged: {message}", self.name), None, None)
    }

    /// Goes from an object to the next one on the path. `Err` is the end of the way.
    ///
    /// `read` is the value of the field of `segment`. The way ends with `Missing` if the object does not have
    /// the field, and with a null object if the value is null. Fails if the value is not a list where the
    /// segment has an index, is too short, is not an object, or has another type than the segment says.
    /// `next` is only used for the error message.
    fn follow(
        &self,
        read: ReadResult,
        segment: &Segment,
        next: Option<&Segment>,
    ) -> Outcome<Result<ObjectData, LedgerSource>> {
        if read.field_is_missing {
            return Ok(Err(LedgerSource::Missing));
        }
        let response_key = segment.key.response_key();
        let mut value = read.value;
        for &index in &segment.indices {
            let EngineValue::List(items) = &value else {
                return Err(self.diverged(&format!("expected list at `{response_key}`")));
            };
            let item = items.get(index).cloned();
            value = item.ok_or_else(|| {
                let size = items.len();
                self.diverged(&format!("list at `{response_key}` has {size} items, expected index {index}"))
            })?;
        }
        if value.is_null() {
            return Ok(Err(LedgerSource::Resolved(None)));
        }
        let object = as_object_data(&value).ok_or_else(|| {
            let place = next.map(|next| format!(" at `{}`", next.key.response_key())).unwrap_or_default();
            self.diverged(&format!("expected object{place}, found {value:?}"))
        })?;
        self.check_type(&object.object_type().name, &segment.object_type)?;
        Ok(Ok(object))
    }
}

/// Registers a materialization of `requested` as pending. Fails if there is nothing to request.
fn reserve(state: &mut State, requested: KeyTree) -> Outcome<Arc<Pending>> {
    if requested.is_empty() {
        return Err(illegal_state("Check failed.".into()));
    }
    let pending = Arc::new(Pending { requested, done: CompletableDeferred::new(None) });
    state.pending.push(pending.clone());
    Ok(pending)
}

/// Makes sure that a pending materialization is removed and its waiters are woken, however it ends.
struct Reservation<'a> {
    ledger: &'a MatLedgerImpl,
    pending: Arc<Pending>,
    is_done: bool,
}
impl Reservation<'_> {
    /// Removes the pending entry and records the result, if there is one. Does not wake the waiters.
    fn finish(&mut self, result: Option<MatResult>) {
        self.is_done = true;
        let mut state = self.ledger.state();
        state.pending.retain(|pending| !Arc::ptr_eq(pending, &self.pending));
        if let Some(result) = result {
            state.record(result);
        }
    }
    /// Removes the pending entry and fails the waiters.
    fn fail(&mut self, failure: Throwable) {
        self.finish(None);
        self.pending.done.complete_exceptionally(failure);
    }
}
impl Drop for Reservation<'_> {
    fn drop(&mut self) {
        if !self.is_done {
            self.fail(cancellation("The materialization was cancelled"));
        }
    }
}

/// An `IllegalStateException` with this message.
fn illegal_state(message: String) -> Throwable {
    IllegalStateException(message).into()
}

impl MatLedger for MatLedgerImpl {
    fn ensure_coverage<'a>(
        &'a self,
        requested: &'a KeyTree,
        selection_handle: &'a Arc<dyn ExecutionHandle>,
    ) -> BoxFuture<'a, Outcome<()>> {
        async move {
            loop {
                if !self.covers(requested) {
                    self.inspect_returned_coverage().await?;
                }
                match self.next_action(requested)? {
                    Action::Complete => return Ok(()),
                    Action::Wait(done) => done.await?,
                    // A failed source is reported by the fields that read it.
                    Action::Materialize(pending) => {
                        let _ = self.materialize(pending, selection_handle).await?;
                    }
                }
            }
        }
        .boxed()
    }

    fn covers(&self, requested: &KeyTree) -> bool {
        let coverage = self.state().coverage.clone();
        requested.is_covered_by(&coverage)
    }

    fn resolve_source<'a>(&'a self, path: &'a MatPath, key: &'a Key) -> BoxFuture<'a, Outcome<LedgerSource>> {
        async move {
            let mut state = self.state().clone();
            let root_type = self.expected_root_type(&state, path)?;
            if state.needs_inspection(path, key) {
                self.inspect_returned_coverage().await?;
                state = self.state().clone();
            }
            let result = state.result_for(path, key).ok_or_else(|| {
                let way: Vec<_> = path.segments.iter().map(|segment| segment.key.to_string()).collect();
                let way = way.join(", ");
                let message = format!("no mat result of {} covers key `{key}` at path [{way}]", self.name);
                materialization_exception(message, None, None)
            })?;
            let Some(mut object) = result.source.clone()? else { return Ok(LedgerSource::Resolved(None)) };
            self.check_type(&object.object_type().name, &root_type)?;
            for (index, segment) in path.segments.iter().enumerate() {
                let key = &segment.key;
                let read = self.field_value_reader.read(&*object, key.name(), key.response_key()).await?;
                match self.follow(read, segment, path.segments.get(index + 1))? {
                    Ok(next) => object = next,
                    Err(end) => return Ok(end),
                }
            }
            Ok(LedgerSource::Resolved(Some(object)))
        }
        .boxed()
    }

    fn resolve_source_if_ready(&self, path: &MatPath, key: &Key) -> Outcome<Option<LedgerSource>> {
        let (root_type, result) = {
            let state = self.state();
            let root_type = self.expected_root_type(&state, path)?;
            if state.needs_inspection(path, key) {
                return Ok(None);
            }
            (root_type, state.result_for(path, key))
        };
        let Some(result) = result else { return Ok(None) };
        let Some(mut object) = result.source.clone()? else { return Ok(Some(LedgerSource::Resolved(None))) };
        self.check_type(&object.object_type().name, &root_type)?;
        for (index, segment) in path.segments.iter().enumerate() {
            let key = &segment.key;
            let read = self.field_value_reader.read_if_ready(&*object, key.name(), key.response_key())?;
            let Some(read) = read else { return Ok(None) };
            match self.follow(read, segment, path.segments.get(index + 1))? {
                Ok(next) => object = next,
                Err(end) => return Ok(Some(end)),
            }
        }
        Ok(Some(LedgerSource::Resolved(Some(object))))
    }

    fn clear(&self) {
        // Dropping the data can run code of tenants, so not under the lock.
        let state = std::mem::take(&mut *self.state());
        drop(state);
        self.mat.clear();
    }

    fn subtree_at<'a>(&'a self, path: &'a MatPath) -> BoxFuture<'a, Outcome<KeyTree>> {
        async move {
            self.inspect_returned_coverage().await?;
            let coverage = self.state().coverage.clone();
            Ok(coverage.subtree_at(path))
        }
        .boxed()
    }
}
