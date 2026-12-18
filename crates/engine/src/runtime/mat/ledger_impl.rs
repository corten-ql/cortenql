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

type ObjectData = Arc<dyn EngineObjectData>;

/// Keeps the results of one [`Mat`].
///
/// Requests for different fields are materialized at the same time, so each field is asked for once.
/// For fields that are being materialized already, a request waits. A resolver can also return fields
/// that it was not asked for. If several results have a field, the first one counts.
pub struct MatLedgerImpl {
    /// For error messages.
    name: String,
    mat: Box<dyn Mat>,
    /// Reads the fields on the way to an object.
    field_value_reader: Arc<dyn MaterializedFieldValueReader>,
    /// Never locked while materializing, because that may read from this ledger.
    state: Mutex<State>,
}

#[derive(Default, Clone)]
struct State {
    results: Vec<Recorded>,
    coverage: KeyTree,
    root_type: Option<Name>,
    pending: Vec<Arc<Pending>>,
}
#[derive(Clone)]
struct Recorded {
    result: Arc<MatResult>,
    /// What the result has without being asked for, once that is known.
    returned: Option<KeyTree>,
}
/// Fields that are being materialized.
struct Pending {
    requested: KeyTree,
    done: CompletableDeferred<()>,
}

impl Recorded {
    fn needs_inspection(&self) -> bool {
        self.returned.is_none() && self.result.returned_coverage.is_some()
    }
    fn was_asked_for(&self, path: &MatPath, key: &Key) -> bool {
        self.result.coverage.subtree_at(path).contains_key(path.terminal_type(), key)
    }
    fn has(&self, path: &MatPath, key: &Key) -> bool {
        let returned = self.returned.as_ref();
        self.was_asked_for(path, key)
            || returned.is_some_and(|tree| tree.subtree_at(path).contains_key(path.terminal_type(), key))
    }
}
impl State {
    fn record(&mut self, result: MatResult) {
        self.coverage = self.coverage.plus(&result.coverage);
        if let (None, Ok(Some(source))) = (&self.root_type, &result.source) {
            self.root_type = Some(source.object_type().name.clone());
        }
        self.results.push(Recorded { result: Arc::new(result), returned: None });
    }
    fn result_for(&self, path: &MatPath, key: &Key) -> Option<Arc<MatResult>> {
        self.results.iter().find(|recorded| recorded.has(path, key)).map(|recorded| recorded.result.clone())
    }
    /// Whether an earlier result might have the field without being asked for it.
    fn needs_inspection(&self, path: &MatPath, key: &Key) -> bool {
        let before = self.results.iter().take_while(|recorded| !recorded.was_asked_for(path, key));
        before.into_iter().any(Recorded::needs_inspection)
    }
}

enum Action {
    Complete,
    Wait(Deferred<()>),
    Materialize(Arc<Pending>),
}

impl MatLedgerImpl {
    pub fn new(name: String, mat: Box<dyn Mat>, field_value_reader: Arc<dyn MaterializedFieldValueReader>) -> Self {
        Self { name, mat, field_value_reader, state: Mutex::default() }
    }

    fn state(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Records a result that is there before anything is materialized.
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

    /// Materializes the first result, and gives its object.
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

    fn check_uninitialized(&self, state: &State) -> Outcome<()> {
        if state.results.is_empty() && state.pending.is_empty() {
            return Ok(());
        }
        Err(illegal_state(format!("Mat ledger for {} is already initialized", self.name)))
    }

    /// Gives the source of the result. Wakes the requests that wait for it, also if it fails or if
    /// this is dropped.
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

    /// Finds out what the results have without being asked for. A failure counts as nothing, so that
    /// a broken field does not affect others.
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

    fn expected_root_type(&self, state: &State, path: &MatPath) -> Outcome<Name> {
        let expected = state.root_type.as_ref().unwrap_or(&path.root_type);
        self.check_type(&path.root_type, expected)?;
        Ok(expected.clone())
    }
    fn check_type(&self, actual: &Name, expected: &Name) -> Outcome<()> {
        if actual == expected {
            return Ok(());
        }
        Err(self.diverged(&format!("expected object of type `{expected}`, found `{actual}`")))
    }
    fn diverged(&self, message: &str) -> Throwable {
        materialization_exception(format!("mat result of {} diverged: {message}", self.name), None, None)
    }

    /// Goes from an object to the next one on the path. `Err` is the end of the way.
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

fn reserve(state: &mut State, requested: KeyTree) -> Outcome<Arc<Pending>> {
    if requested.is_empty() {
        return Err(illegal_state("Check failed.".into()));
    }
    let pending = Arc::new(Pending { requested, done: CompletableDeferred::new(None) });
    state.pending.push(pending.clone());
    Ok(pending)
}

struct Reservation<'a> {
    ledger: &'a MatLedgerImpl,
    pending: Arc<Pending>,
    is_done: bool,
}
impl Reservation<'_> {
    fn finish(&mut self, result: Option<MatResult>) {
        self.is_done = true;
        let mut state = self.ledger.state();
        state.pending.retain(|pending| !Arc::ptr_eq(pending, &self.pending));
        if let Some(result) = result {
            state.record(result);
        }
    }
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

    fn subtree_at<'a>(&'a self, path: &'a MatPath) -> BoxFuture<'a, Outcome<KeyTree>> {
        async move {
            self.inspect_returned_coverage().await?;
            let coverage = self.state().coverage.clone();
            Ok(coverage.subtree_at(path))
        }
        .boxed()
    }
}
