//! Delivers the parts of a response that `@defer` allows to come later (sections 6.4.6 and 6.4.7 of
//! the incremental delivery proposal). Upstream: `ExecutionSession`, `CreateWorkQueue` and
//! `YieldIncrementalResults`.
//!
//! A request that may be incremental gets a [`Delivery`], and its caller keeps the [`Delivered`] end. If the
//! operation has deferred work, the request calls `Delivery::deliver`: the initial result goes out first, then a
//! [`WorkQueue`] runs the deferred tasks and each batch of its events becomes one `IncrementalUpdate`.
//! `Delivered::from_request` waits for whichever comes first, a complete result or an initial one, and in the
//! second case keeps the request running in the background while the client reads the updates.
use std::collections::HashMap;
use std::future::Future;
use std::sync::{Arc, Mutex, PoisonError};

use cortenql_errors::throwable::Throwable;
use futures_util::future::{abortable, select, BoxFuture, Either, FutureExt};
use futures_util::stream::{self, FuturesUnordered, StreamExt};
use tokio::sync::{mpsc, oneshot};
use tokio::task::JoinHandle;

use crate::api::execution_result::{
    CompletedEntry, EngineExecutionResult, ExecutionResult, IncrementalEntry, IncrementalExecutionResult,
    IncrementalUpdate, PendingEntry,
};
use crate::api::result_path::ResultPath;
use crate::deferred::deferred::Outcome;
use crate::deferred::job::cancellation;
use crate::runtime::execution::field_helpers::illegal_state;
use crate::runtime::execution::group::Work;
use crate::runtime::incremental::defer::{DeliveryGroup, GroupIds};
use crate::runtime::instrumentation::IncrementalObserver;
use crate::runtime::work_graph::{GroupValue, WorkEvent, WorkGraph};

/// Runs deferred work.
pub struct WorkQueue {
    /// Knows which tasks each group waits for, and which groups are pending.
    graph: WorkGraph,
    /// The groups that the client is told about first.
    pub initial_groups: Vec<Arc<DeliveryGroup>>,
}
impl WorkQueue {
    /// Takes the deferred work of an operation, and marks its outermost groups as pending.
    pub fn new(work: Work) -> Self {
        let mut graph = WorkGraph::new(work);
        let initial_groups = graph.mark_initial_groups_pending();
        Self { graph, initial_groups }
    }

    /// Runs the tasks until no group is pending, and calls `on_events` with what happened.
    ///
    /// All tasks that can run are started and run at the same time. The tasks that are done at one moment are
    /// reported together, in one call. Tasks whose results nobody needs any more are aborted. An `Err` is a mistake
    /// in the engine, since the failures of fields are in the results. Dropping the future stops the tasks.
    pub async fn run(mut self, mut on_events: impl FnMut(Vec<WorkEvent>)) -> Outcome<()> {
        let mut running = FuturesUnordered::new();
        let mut handles = HashMap::new();
        loop {
            for (id, task) in self.graph.claim_tasks() {
                let (result, handle) = abortable(task.run());
                handles.insert(id, handle);
                running.push(result.map(move |result| (id, result)));
            }
            if self.graph.has_pending_groups() {
                let first = running.next().await;
                let mut done = vec![first.ok_or_else(|| illegal_state("Pending groups have no runnable tasks"))?];
                while let Some(Some(next)) = running.next().now_or_never() {
                    done.push(next);
                }
                let mut results = Vec::with_capacity(done.len());
                for (id, result) in done {
                    handles.remove(&id);
                    if let (Ok(result), false) = (result, self.graph.can_discard(id)) {
                        results.push((id, result?));
                    }
                }
                self.graph.complete_tasks(results);
            }
            let events = self.graph.process_pending_groups();
            handles.retain(|id, handle| {
                let is_needed = !self.graph.can_discard(*id);
                if !is_needed {
                    handle.abort();
                }
                is_needed
            });
            if !events.is_empty() {
                on_events(events);
            }
            if !self.graph.has_pending_groups() {
                return Ok(());
            }
        }
    }
}

/// The `pending` entries for the groups: their id, path and label.
pub fn pending_entries(ids: &GroupIds, groups: &[Arc<DeliveryGroup>]) -> Vec<PendingEntry> {
    let entry = |group: &Arc<DeliveryGroup>| PendingEntry {
        id: ids.ensure(group),
        path: group.path.clone(),
        label: group.label.clone(),
    };
    groups.iter().map(entry).collect()
}

/// One payload for the client, from the events of one moment.
///
/// Values become `incremental` entries, finished groups `completed` entries (with errors if they failed), and the
/// groups that a finished group starts become `pending`. `has_next` is `false` once the work has terminated.
pub fn to_update(ids: &GroupIds, events: Vec<WorkEvent>) -> IncrementalUpdate {
    let mut update =
        IncrementalUpdate { has_next: true, incremental: Vec::new(), completed: Vec::new(), pending: Vec::new() };
    for event in events {
        match event {
            WorkEvent::GroupValue(group, value) => update.incremental.push(incremental_entry(ids, &group, value)),
            WorkEvent::GroupSuccess { group, new_groups } => {
                update.completed.push(CompletedEntry { id: ids.ensure(&group), errors: Vec::new() });
                update.pending.extend(pending_entries(ids, &new_groups));
            }
            WorkEvent::GroupFailure(group, errors) => {
                update.completed.push(CompletedEntry { id: ids.ensure(&group), errors });
            }
            WorkEvent::Terminated => update.has_next = false,
        }
    }
    update
}

/// The entry for a value of a group. Its `sub_path` is the path of the value below the path of the group.
///
/// Panics if the value is not below the group, which would be a mistake in the engine.
fn incremental_entry(ids: &GroupIds, group: &Arc<DeliveryGroup>, value: GroupValue) -> IncrementalEntry {
    let path = value.path.to_vec();
    let below = path.strip_prefix(&group.path.to_vec()[..]);
    let below = below.expect("Incremental values must be below their group's response path");
    let sub_path = (!below.is_empty()).then(|| below.iter().cloned().collect::<ResultPath>());
    IncrementalEntry::Object { id: ids.ensure(group), data: value.data, errors: value.errors, sub_path }
}

/// Tells the observer of a request about everything that the client gets, and about the end.
#[derive(Default, Clone)]
pub(crate) struct Observing(Arc<Mutex<OnEnd>>);
/// The observer, until the end has been reported.
///
/// If it is dropped while it still has the observer, the request was dropped, and the observer is told about a
/// cancellation.
#[derive(Default)]
struct OnEnd(Option<Arc<dyn IncrementalObserver>>);

impl Observing {
    /// Sets the observer of the request. `None` observes nothing.
    pub fn start(&self, observer: Option<Arc<dyn IncrementalObserver>>) {
        self.0.lock().unwrap_or_else(PoisonError::into_inner).0 = observer;
    }
    /// The observer, unless the end has been reported already.
    fn observer(&self) -> Option<Arc<dyn IncrementalObserver>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner).0.clone()
    }
    /// Reports the first result. `pending` is empty if the result is complete.
    pub fn initial_result(&self, result: &ExecutionResult, pending: &[PendingEntry]) {
        if let Some(observer) = self.observer() {
            observer.on_initial_result(result, pending);
        }
    }
    /// Reports a later payload.
    fn update(&self, update: &IncrementalUpdate) {
        if let Some(observer) = self.observer() {
            observer.on_update(update);
        }
    }
    /// Reports the end, once: later calls and the drop do nothing.
    pub fn completed(&self, failure: Option<&Throwable>) {
        let observer = self.0.lock().unwrap_or_else(PoisonError::into_inner).0.take();
        if let Some(observer) = observer {
            observer.on_completed(failure);
        }
    }
}
/// Without a result, the request was dropped.
impl Drop for OnEnd {
    fn drop(&mut self) {
        if let Some(observer) = self.0.take() {
            observer.on_completed(Some(&cancellation("Incremental execution cancelled")));
        }
    }
}

/// The first result, with the groups that are still to come.
type InitialResult = (ExecutionResult, Vec<PendingEntry>);

/// Where a request puts its results if they do not come all at once.
///
/// This is the sending end. It is only used if the operation has deferred work.
pub(crate) struct Delivery {
    initial: oneshot::Sender<InitialResult>,
    updates: mpsc::UnboundedSender<IncrementalUpdate>,
}
/// The receiving end of a `Delivery`, which becomes the result of the request.
pub(crate) struct Delivered {
    initial: oneshot::Receiver<InitialResult>,
    updates: mpsc::UnboundedReceiver<IncrementalUpdate>,
}
/// A connected pair of ends for one request.
pub(crate) fn delivery() -> (Delivery, Delivered) {
    let (send_initial, initial) = oneshot::channel();
    // Not bounded, so that a slow client does not hold up the execution.
    let (send_updates, updates) = mpsc::unbounded_channel();
    (Delivery { initial: send_initial, updates: send_updates }, Delivered { initial, updates })
}

impl Delivery {
    /// Delivers the first result, and then everything that is left.
    ///
    /// The observer sees each part before it is sent. Parts are still produced if nobody receives them; the caller
    /// stops the work by dropping this future. `Err` is a mistake in the engine.
    pub async fn deliver(
        self,
        result: ExecutionResult,
        work: Work,
        ids: &GroupIds,
        observing: &Observing,
    ) -> Outcome<()> {
        let queue = WorkQueue::new(work);
        let pending = pending_entries(ids, &queue.initial_groups);
        observing.initial_result(&result, &pending);
        // If nobody receives the results, the request is being cancelled.
        let _ = self.initial.send((result, pending));
        let on_events = |events| {
            let update = to_update(ids, events);
            observing.update(&update);
            let _ = self.updates.send(update);
        };
        queue.run(on_events).await
    }
}

/// A request gives its result, or `None` if it put that in its `Delivery`.
type Request = BoxFuture<'static, Outcome<Option<ExecutionResult>>>;

impl Delivered {
    /// Turns a request and its deliveries into the result for the caller.
    ///
    /// Gives the first result as soon as it is there. The request then goes on in the background, until it is done or
    /// the result is dropped. If the request ends without a delivery, its own result is returned as a complete one.
    /// The stream of updates ends with an `Err` if the request fails or is cancelled after the first result.
    pub async fn from_request(self, request: Request) -> Outcome<EngineExecutionResult> {
        let Self { initial, updates } = self;
        let (initial, request) = match select(initial, request).await {
            Either::Left((Ok(initial), request)) => (initial, request),
            // It is never sent if the result is complete.
            Either::Left((Err(_), request)) => return complete(request.await),
            Either::Right((result, mut initial)) => match initial.try_recv() {
                Ok(initial) => (initial, std::future::ready(result).boxed()),
                Err(_) => return complete(result),
            },
        };
        let (result, pending) = initial;
        let rest = (updates, Some(AbortOnDrop(tokio::spawn(request))));
        let updates = stream::unfold(rest, |(mut updates, mut request)| async move {
            if let Some(update) = updates.recv().await {
                return Some((Ok(update), (updates, request)));
            }
            let end = (&mut request.take()?.0).await;
            let end = end.unwrap_or_else(|_| Err(cancellation("Incremental execution cancelled")));
            end.err().map(|failure| (Err(failure), (updates, None)))
        });
        let result = IncrementalExecutionResult::new(result, pending, true, updates.boxed());
        Ok(EngineExecutionResult::Incremental(result))
    }
}

/// The result of a request that delivered nothing. Fails if the request has no result either.
fn complete(result: Outcome<Option<ExecutionResult>>) -> Outcome<EngineExecutionResult> {
    let result = result?.ok_or_else(|| illegal_state("The request has no result"))?;
    Ok(EngineExecutionResult::Complete(result))
}

/// Aborts the task when it is dropped.
struct AbortOnDrop<T>(JoinHandle<T>);
impl<T> Drop for AbortOnDrop<T> {
    fn drop(&mut self) {
        self.0.abort();
    }
}

/// Does the work while `fetching` goes on, and returns the result of the work.
///
/// If `fetching` fails first, that failure is returned: some fields then never get a value, and waiting for
/// them would not end. Once `fetching` has succeeded, only the work is waited for.
pub(crate) async fn while_fetching<T>(
    fetching: impl Future<Output = Outcome<()>>,
    work: impl Future<Output = T>,
) -> Outcome<T> {
    match select(Box::pin(fetching), Box::pin(work)).await {
        Either::Left((Err(failure), _)) => Err(failure),
        Either::Left((Ok(()), work)) => Ok(work.await),
        Either::Right((result, _)) => Ok(result),
    }
}
