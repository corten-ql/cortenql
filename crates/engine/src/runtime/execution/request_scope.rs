//! Keeps the work of one request together.
//!
//! Every task that the engine starts for a request goes through its `RequestScope`: field fetches that
//! have to wait, child plans, shadow executions. The scope owns the job that cancels them and the
//! dispatcher that runs the batches of data loaders when all of them wait. It counts the tasks, so
//! that the request only ends when all of them have stopped. Parts of a request (`run_part`,
//! `run_isolated`) have a scope of their own below that of the request, which can be cancelled alone.
use std::collections::HashMap;
use std::future::Future;
use std::panic::AssertUnwindSafe;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError, Weak};

use cortenql_errors::throwable::Throwable;
use futures_util::future::{BoxFuture, FutureExt};
use tokio::sync::watch;
use tokio::task::AbortHandle;

use crate::dataloader::next_tick_dispatcher::{NextTickDispatcher, NextTickOptions};
use crate::deferred::coroutine_context::{current_request_parent_job_or_null, CoroutineContext};
use crate::deferred::deferred::{Deferred, Outcome};
use crate::deferred::deferred_extensions::{as_deferred_with, fatal_cancellation, Value};
use crate::deferred::job::{cancellation, Job};
use crate::logging::logger;

/// Starts the asynchronous work of a request. Cheap to clone.
///
/// Work may go on after the response is complete, such as a child plan that nothing waited for. The
/// request ends by cancelling such work and waiting until it has stopped.
///
/// A request within a request gets its own scope, which the outer one can cancel. Upstream it uses
/// the outer scope, so there the leftover work may run until the outer request ends.
#[derive(Clone)]
pub struct RequestScope(Arc<Inner>);

/// The shared state of a `RequestScope`.
struct Inner {
    /// Cancelling it aborts the tasks of this scope. The job of a part is a child of the job of the
    /// scope that the part belongs to.
    job: Job,
    /// Runs batches of data loaders when all work of this request is waiting.
    dispatcher: NextTickDispatcher,
    /// The tasks of this scope and of its parts that have not stopped.
    tasks: Arc<Tasks>,
    /// For a part of a request.
    parent: Option<RequestScope>,
    /// Whether a panic only cancels this part. Always for a whole request.
    is_isolated: bool,
    /// The tasks of parts that were cancelled, which may not have stopped yet.
    cancelled_parts: Mutex<Vec<Weak<Tasks>>>,
}

/// The tasks that have not stopped yet.
struct Tasks {
    running: Mutex<Running>,
    /// The number of tasks in `running`, for those who wait until it is zero.
    count: watch::Sender<usize>,
}
/// The handles of the tasks that have not stopped, by an id that is unique in the scope.
#[derive(Default)]
struct Running {
    next_id: u64,
    /// `None` while the task is being started.
    handles: HashMap<u64, Option<AbortHandle>>,
}

impl RequestScope {
    /// A scope for `job`. Cancelling the job stops the tasks. `parent` is the scope that this is a
    /// part of, and `is_isolated` says whether a panic in a task only cancels this scope.
    fn new(job: Job, dispatcher: NextTickDispatcher, parent: Option<RequestScope>, is_isolated: bool) -> Self {
        let tasks = Arc::new(Tasks { running: Mutex::default(), count: watch::Sender::new(0) });
        let to_abort = Arc::downgrade(&tasks);
        job.on_cancel(move |_| {
            if let Some(tasks) = to_abort.upgrade() {
                tasks.abort_all();
            }
        });
        Self(Arc::new(Inner { job, dispatcher, tasks, parent, is_isolated, cancelled_parts: Mutex::default() }))
    }

    /// Runs `block` as a part of this request. Dropping the future cancels the work that the part
    /// has started. Work that is left when the block is done goes on until the request ends.
    pub async fn run_part<T, F>(&self, block: impl FnOnce(RequestScope) -> F) -> T
    where
        F: Future<Output = T>,
    {
        let job = Job::supervisor(Some(&self.0.job));
        let part = Self::new(job, self.0.dispatcher.clone(), Some(self.clone()), false);
        let mut cancel = CancelPartOnDrop(Some(part.clone()));
        let result = block(part).await;
        cancel.0 = None;
        result
    }

    /// Runs `block` as a part that cannot cancel the rest of the request. A panic ends in an `Err`.
    /// Work that is left when the block is done is cancelled.
    pub async fn run_isolated<T, F>(&self, block: impl FnOnce(RequestScope) -> F) -> Outcome<T>
    where
        T: Send + 'static,
        F: Future<Output = Outcome<T>> + Send + 'static,
    {
        let job = Job::supervisor(Some(&self.0.job));
        let part = Self::new(job, self.0.dispatcher.clone(), Some(self.clone()), true);
        part.execute(block).await
    }

    /// The scope of the whole request.
    fn root(&self) -> &Self {
        self.lineage().last().expect("has at least this scope")
    }
    /// This scope and the ones that it is a part of.
    fn lineage(&self) -> impl Iterator<Item = &Self> {
        std::iter::successors(Some(self), |scope| scope.0.parent.as_ref())
    }

    /// Waits until the parts that were cancelled have really stopped, so that they do not overlap
    /// with what comes next.
    pub async fn wait_for_cancelled_parts(&self) {
        loop {
            let part = lock(&self.root().0.cancelled_parts).pop();
            let Some(part) = part else { return };
            if let Some(tasks) = part.upgrade() {
                tasks.wait_until_stopped().await;
            }
        }
    }

    /// Runs `block` as a request. Must be called on a Tokio runtime. Dropping the future cancels
    /// the request.
    ///
    /// Gives the result of `block`, or a cancellation if the request was cancelled or a task of it
    /// panicked. Returns only when all tasks of the request have stopped. If this is called within
    /// another request, cancelling that one cancels this one too.
    pub async fn run<T, F>(block: impl FnOnce(RequestScope) -> F) -> Outcome<T>
    where
        T: Send + 'static,
        F: Future<Output = Outcome<T>> + Send + 'static,
    {
        let parent = current_request_parent_job_or_null().filter(Job::is_active);
        let job = Job::supervisor(parent.as_ref());
        let log_failure = |failure: Throwable| log_uncaught(&failure);
        let options = NextTickOptions {
            parent_job: Some(job.clone()),
            exception_handler: Some(Arc::new(log_failure)),
            ..Default::default()
        };
        Self::new(job, NextTickDispatcher::new(options), None, true).execute(block).await
    }

    /// Runs `block` as a task of this scope and waits for its result. Then cancels what is left of
    /// the scope and waits until all of its tasks have stopped.
    async fn execute<T, F>(self, block: impl FnOnce(RequestScope) -> F) -> Outcome<T>
    where
        T: Send + 'static,
        F: Future<Output = Outcome<T>> + Send + 'static,
    {
        let job = self.0.job.clone();
        // Also when this future is dropped.
        let _cancel = CancelOnDrop(job.clone());

        let (send, receive) = tokio::sync::oneshot::channel();
        let execution = block(self.clone());
        self.start(async move {
            let _ = send.send(execution.await);
        });
        // The sender is dropped without a result if the request was cancelled or panicked.
        let result = receive
            .await
            .unwrap_or_else(|_| Err(job.cancellation().unwrap_or_else(|| cancellation("The request was cancelled"))));
        job.cancel(cancellation("Request complete. Cleaning up request scope."));
        self.0.tasks.wait_until_stopped().await;
        result
    }

    /// The job of this scope. Cancelling it cancels the work that was started here.
    pub fn job(&self) -> &Job {
        &self.0.job
    }

    /// Runs the future in the background. Its failure is only logged. Upstream: `launchOnRootScope`.
    pub fn launch(&self, future: impl Future<Output = Outcome<()>> + Send + 'static) {
        self.start(async move {
            if let Err(failure) = future.await {
                if !failure.is_cancellation() {
                    log_uncaught(&failure);
                }
            }
        });
    }

    /// Starts the future, and gives its result. It begins right away if that is possible, so one that
    /// does not have to wait is completed at once. Upstream: `scopedAsync` and `scopedFuture`.
    pub fn start_deferred<T: Value>(&self, future: impl Future<Output = Outcome<T>> + Send + 'static) -> Deferred<T> {
        let scope = self.clone();
        let spawn = move |task: BoxFuture<'static, ()>| scope.start(task);
        // Batches form when no work is running, so work must not run here unless it is counted.
        let can_start_here = self.0.dispatcher.is_running_on_current_thread();
        self.context().run(|| as_deferred_with(future, can_start_here, spawn))
    }

    /// Like `start_deferred`, but the future never begins on the stack of the caller.
    pub fn start_on_new_stack<T: Value>(
        &self,
        future: impl Future<Output = Outcome<T>> + Send + 'static,
    ) -> Deferred<T> {
        let scope = self.clone();
        self.context().run(|| as_deferred_with(future, false, move |task: BoxFuture<'static, ()>| scope.start(task)))
    }

    /// The context that the tasks of this scope run in. It makes the job of the scope the current one.
    fn context(&self) -> CoroutineContext {
        let job = Some(self.0.job.clone());
        CoroutineContext { job: job.clone(), default_job: job.clone(), request_parent_job: job }
    }

    /// Spawns the future on the dispatcher, as a task of this scope and of the scopes around it.
    /// A panic cancels the whole request, or the isolated part that this is in.
    fn start(&self, future: impl Future<Output = ()> + Send + 'static) -> AbortHandle {
        let isolated = self.lineage().find(|scope| scope.0.is_isolated);
        let job = isolated.unwrap_or(self).0.job.clone();
        let guarded = async move {
            if let Err(payload) = AssertUnwindSafe(future).catch_unwind().await {
                job.cancel(fatal_cancellation(&*payload));
            }
        };
        // The request waits for the tasks of its parts, too.
        let add = |scope: &Self| RemoveTask { id: scope.0.tasks.add(), tasks: scope.0.tasks.clone() };
        let remove: Vec<_> = self.lineage().map(add).collect();
        let ids: Vec<_> = remove.iter().map(|task| task.id).collect();
        let scoped = self.context().scope(guarded);
        let handle = self.0.dispatcher.spawn(async move {
            let _remove = remove;
            scoped.await;
        });
        for (scope, id) in self.lineage().zip(ids) {
            scope.0.tasks.started(id, handle.abort_handle(), &scope.0.job);
        }
        handle.abort_handle()
    }
}

/// Locks a mutex, also if a thread panicked while it held the lock.
fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Logs the failure of background work that nothing waits for.
fn log_uncaught(failure: &Throwable) {
    logger::<RequestScope>().error(format!("Uncaught exception in request scope: {failure:?}"));
}

impl Tasks {
    fn lock(&self) -> MutexGuard<'_, Running> {
        lock(&self.running)
    }
    /// Counts a task that is about to start. Gives its id.
    fn add(&self) -> u64 {
        let mut running = self.lock();
        let id = running.next_id;
        running.next_id += 1;
        running.handles.insert(id, None);
        self.count.send_replace(running.handles.len());
        id
    }
    /// Stores the handle of a task that was added. Aborts the task if `job` was cancelled meanwhile.
    fn started(&self, id: u64, handle: AbortHandle, job: &Job) {
        // It may have stopped by now.
        if let Some(slot) = self.lock().handles.get_mut(&id) {
            *slot = Some(handle.clone());
        }
        // The request may have been cancelled before the handle was there.
        if !job.is_active() {
            handle.abort();
        }
    }
    /// Aborts the tasks that have a handle. A task that is being started is aborted by `started`.
    fn abort_all(&self) {
        // Aborting can drop a task here, which then needs the lock.
        let handles: Vec<_> = self.lock().handles.values().flatten().cloned().collect();
        handles.iter().for_each(AbortHandle::abort);
    }
    /// Waits until no task is counted.
    async fn wait_until_stopped(&self) {
        let _ = self.count.subscribe().wait_for(|count| *count == 0).await;
    }
}

/// Takes a task out of the count when the task is dropped, however it ended.
struct RemoveTask {
    tasks: Arc<Tasks>,
    id: u64,
}
impl Drop for RemoveTask {
    fn drop(&mut self) {
        let mut running = self.tasks.lock();
        running.handles.remove(&self.id);
        self.tasks.count.send_replace(running.handles.len());
    }
}

/// Cancels the job of a request when the future that runs the request is dropped or done.
struct CancelOnDrop(Job);
impl Drop for CancelOnDrop {
    fn drop(&mut self) {
        self.0.cancel(cancellation("The request was dropped"));
    }
}

/// Cancels a part whose caller was dropped before the part was done, and records its tasks for
/// `wait_for_cancelled_parts`. Holds `None` once the part is done.
struct CancelPartOnDrop(Option<RequestScope>);
impl Drop for CancelPartOnDrop {
    fn drop(&mut self) {
        if let Some(part) = &self.0 {
            lock(&part.root().0.cancelled_parts).push(Arc::downgrade(&part.0.tasks));
            part.0.job.cancel(cancellation("The caller no longer waits for this part of the request"));
        }
    }
}
