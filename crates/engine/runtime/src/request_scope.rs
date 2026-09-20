//! Keeps the work of one request together.
use std::collections::HashMap;
use std::future::Future;
use std::panic::AssertUnwindSafe;
use std::sync::{Arc, Mutex, PoisonError};

use futures_util::future::{BoxFuture, FutureExt};
use tokio::sync::watch;
use tokio::task::AbortHandle;
use vd_shared_dataloader::next_tick_dispatcher::{NextTickDispatcher, NextTickOptions};
use vd_shared_deferred::deferred::{Deferred, Outcome};
use vd_shared_deferred::deferred_extensions::{as_deferred_with, fatal_cancellation, Value};
use vd_shared_deferred::job::{cancellation, Job};
use vd_shared_deferred::thread_local_coroutine_context_manager::{
    current_request_parent_job_or_null, CoroutineContext,
};
use vd_shared_errors::throwable::Throwable;
use vd_shared_utils::logger_property::logger;

/// Starts the asynchronous work of a request. Cheap to clone.
///
/// Work may go on after the response is complete, such as a child plan that nothing waited for. The
/// request ends by cancelling such work and waiting until it has stopped.
///
/// A request within a request gets its own scope, which the outer one can cancel. Upstream it uses
/// the outer scope, so there the leftover work may run until the outer request ends.
#[derive(Clone)]
pub struct RequestScope(Arc<Inner>);

struct Inner {
    job: Job,
    /// Runs batches of data loaders when all work of this request is waiting.
    dispatcher: NextTickDispatcher,
    tasks: Arc<Tasks>,
}

/// The tasks that have not stopped yet.
struct Tasks {
    running: Mutex<Running>,
    count: watch::Sender<usize>,
}
#[derive(Default)]
struct Running {
    next_id: u64,
    /// `None` while the task is being started.
    handles: HashMap<u64, Option<AbortHandle>>,
}

impl RequestScope {
    /// Runs `block` as a request. Must be called on a Tokio runtime. Dropping the future cancels
    /// the request.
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
        let scope = Self(Arc::new(Inner {
            job: job.clone(),
            dispatcher: NextTickDispatcher::new(options),
            tasks: Arc::new(Tasks { running: Mutex::default(), count: watch::Sender::new(0) }),
        }));
        let tasks = Arc::downgrade(&scope.0.tasks);
        job.on_cancel(move |_| {
            if let Some(tasks) = tasks.upgrade() {
                tasks.abort_all();
            }
        });
        // Also when this future is dropped.
        let _cancel = CancelOnDrop(job.clone());

        let (send, receive) = tokio::sync::oneshot::channel();
        let execution = block(scope.clone());
        scope.start(async move {
            let _ = send.send(execution.await);
        });
        // The sender is dropped without a result if the request was cancelled or panicked.
        let result = receive.await.unwrap_or_else(|_| {
            Err(job.cancellation().unwrap_or_else(|| cancellation("The request was cancelled")))
        });
        job.cancel(cancellation("Request complete. Cleaning up request scope."));
        scope.0.tasks.wait_until_stopped().await;
        result
    }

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

    fn context(&self) -> CoroutineContext {
        let job = Some(self.0.job.clone());
        CoroutineContext { job: job.clone(), default_job: job.clone(), request_parent_job: job }
    }

    /// A panic cancels the whole request.
    fn start(&self, future: impl Future<Output = ()> + Send + 'static) -> AbortHandle {
        let job = self.0.job.clone();
        let guarded = async move {
            if let Err(payload) = AssertUnwindSafe(future).catch_unwind().await {
                job.cancel(fatal_cancellation(&*payload));
            }
        };
        let tasks = &self.0.tasks;
        let id = tasks.add();
        let remove = RemoveTask { tasks: tasks.clone(), id };
        let scoped = self.context().scope(guarded);
        let handle = self.0.dispatcher.spawn(async move {
            let _remove = remove;
            scoped.await;
        });
        tasks.started(id, handle.abort_handle(), &self.0.job);
        handle.abort_handle()
    }
}

fn log_uncaught(failure: &Throwable) {
    logger::<RequestScope>().error(format!("Uncaught exception in request scope: {failure:?}"));
}

impl Tasks {
    fn lock(&self) -> std::sync::MutexGuard<'_, Running> {
        self.running.lock().unwrap_or_else(PoisonError::into_inner)
    }
    fn add(&self) -> u64 {
        let mut running = self.lock();
        let id = running.next_id;
        running.next_id += 1;
        running.handles.insert(id, None);
        self.count.send_replace(running.handles.len());
        id
    }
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
    fn abort_all(&self) {
        // Aborting can drop a task here, which then needs the lock.
        let handles: Vec<_> = self.lock().handles.values().flatten().cloned().collect();
        handles.iter().for_each(AbortHandle::abort);
    }
    async fn wait_until_stopped(&self) {
        let _ = self.count.subscribe().wait_for(|count| *count == 0).await;
    }
}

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

struct CancelOnDrop(Job);
impl Drop for CancelOnDrop {
    fn drop(&mut self) {
        self.0.cancel(cancellation("The request was dropped"));
    }
}
