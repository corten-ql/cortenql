//! Keeps the work of one request together.
//!
//! Every task that the engine starts for a request goes through its `RequestScope`: field fetches that
//! have to wait, child plans. The dispatcher of the scope runs all of them in the one future of the request, and
//! the batches of data loaders when all of them wait. They end when that future is done or dropped. Parts of a
//! request (`run_part`) have a scope of their own below that of the request, which can be cancelled alone.
use std::fmt;
use std::future::Future;
use std::panic::AssertUnwindSafe;
use std::sync::{Arc, Mutex, MutexGuard, OnceLock, PoisonError};

use cortenql_errors::throwable::{CortenQLException, PanicException, Throwable};
use futures_channel::oneshot;
use futures_util::future::{BoxFuture, FutureExt};
use tokio_util::sync::CancellationToken;
use tokio_util::task::TaskTracker;

use crate::dataloader::next_tick_dispatcher::{unless_cancelled, NextTickDispatcher};
use crate::runtime::value::{cancellation, Outcome, Value};

/// Starts the asynchronous work of a request. Cheap to clone.
///
/// Work may go on after the response is complete, such as a child plan that nothing waited for. The
/// request ends by cancelling such work and waiting until it has stopped.
///
/// A request within a request gets its own scope, which ends when the outer one stops waiting for it. Upstream
/// it uses the outer scope, so there the leftover work may run until the outer request ends.
#[derive(Clone)]
pub struct RequestScope(Arc<Inner>);

/// The shared state of a `RequestScope`.
struct Inner {
    /// Cancelling it stops the tasks of this scope. The token of a part is a child of the token of the
    /// scope that the part belongs to.
    token: CancellationToken,
    /// The panic that cancelled the request, if one did. Only used in the scope of the whole request.
    failure: OnceLock<Throwable>,
    /// Runs the tasks, and batches of data loaders when all of them wait.
    dispatcher: NextTickDispatcher,
    /// The tasks of this scope and of its parts that have not stopped. It is always closed, so that
    /// waiting for it ends when there are none.
    tasks: TaskTracker,
    /// For a part of a request.
    parent: Option<RequestScope>,
    /// The tasks of parts that were cancelled, which may not have stopped yet.
    cancelled_parts: Mutex<Vec<TaskTracker>>,
}

impl RequestScope {
    /// The scope of a new request.
    fn request() -> Self {
        let (token, tasks) = (CancellationToken::new(), closed_tracker());
        Self::new(token, tasks, NextTickDispatcher::default(), None)
    }
    /// The scope of a part of this one.
    fn part(&self) -> Self {
        let (token, dispatcher) = (self.0.token.child_token(), self.0.dispatcher.clone());
        Self::new(token, closed_tracker(), dispatcher, Some(self.clone()))
    }
    fn new(
        token: CancellationToken,
        tasks: TaskTracker,
        dispatcher: NextTickDispatcher,
        parent: Option<RequestScope>,
    ) -> Self {
        let (failure, cancelled_parts) = (OnceLock::new(), Mutex::default());
        Self(Arc::new(Inner { token, failure, dispatcher, tasks, parent, cancelled_parts }))
    }

    /// Runs `block` as a part of this request. Dropping the future cancels the work that the part
    /// has started. Work that is left when the block is done goes on until the request ends.
    pub async fn run_part<T, F>(&self, block: impl FnOnce(RequestScope) -> F) -> T
    where
        F: Future<Output = T>,
    {
        let part = self.part();
        let mut cancel = CancelPartOnDrop(Some(part.clone()));
        let result = block(part).await;
        cancel.0 = None;
        result
    }

    /// The scope of the whole request, if this one is a part of it.
    pub fn of_request(&self) -> Option<Self> {
        self.0.parent.is_some().then(|| self.root().clone())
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
            let Some(tasks) = part else { return };
            tasks.wait().await;
        }
    }

    /// Runs `block` as a request, with all of its work in the returned future. Dropping that ends the request.
    ///
    /// Gives the result of `block`, or a cancellation if a task of the request panicked. What is left when `block`
    /// is done is dropped before this returns.
    pub async fn run<T, F>(block: impl FnOnce(RequestScope) -> F) -> Outcome<T>
    where
        T: Send + 'static,
        F: Future<Output = Outcome<T>> + Send + 'static,
    {
        let scope = Self::request();
        let result = scope.spawn(block(scope.clone()));
        scope.0.dispatcher.run(result).await
    }

    /// Whether the work of this scope was cancelled.
    #[cfg(test)]
    pub(crate) fn is_cancelled(&self) -> bool {
        self.0.token.is_cancelled()
    }

    /// Runs the future in the background. Its failure is only logged. Upstream: `launchOnRootScope`.
    pub fn launch(&self, future: impl Future<Output = Outcome<()>> + Send + 'static) {
        self.spawn_task(async move {
            if let Err(failure) = future.await {
                if !failure.is_cancellation() {
                    log::error!("Uncaught exception in request scope: {failure:?}");
                }
            }
        });
    }

    /// Starts the future as a task, and gives its result. It begins right away if that is possible, so one that
    /// does not have to wait is ready at once. Unlike other pending values, this one makes progress also while
    /// nothing waits for it. Upstream: `scopedAsync` and `scopedFuture`.
    pub fn start<T: Clone + Send + Sync + 'static>(
        &self,
        future: impl Future<Output = Outcome<T>> + Send + 'static,
    ) -> Value<T> {
        let mut future = Box::pin(future);
        // Only a task of this request can wait for the next tick.
        if self.0.dispatcher.is_running_on_current_thread() {
            if let Some(outcome) = future.as_mut().now_or_never() {
                return Value::from_outcome(outcome);
            }
        }
        Value::pending(self.spawn(future))
    }

    /// Polls the future once. Gives its result, or the future back if it has to wait.
    pub fn poll_now<T>(&self, mut future: BoxFuture<'static, T>) -> Result<T, BoxFuture<'static, T>> {
        // Only a task of this request can wait for the next tick.
        match self.0.dispatcher.is_running_on_current_thread() {
            true => (&mut future).now_or_never().ok_or(future),
            false => Err(future),
        }
    }

    /// Starts the future as a task, right away if that is possible.
    pub fn begin(&self, future: impl Future<Output = ()> + Send + 'static) {
        if let Err(future) = self.poll_now(future.boxed()) {
            self.spawn_task(future);
        }
    }

    /// Like `start`, but the future never begins on the stack of the caller.
    pub fn start_on_new_stack<T: Clone + Send + Sync + 'static>(
        &self,
        future: impl Future<Output = Outcome<T>> + Send + 'static,
    ) -> Value<T> {
        Value::pending(self.spawn(future))
    }

    /// Lets a value make progress also while nothing waits for it.
    pub fn drive<T: Clone + Send + Sync + 'static>(&self, value: Value<T>) -> Value<T> {
        match value {
            Value::Pending(future) => self.start(future),
            ready => ready,
        }
    }

    /// Like [`Value::wait_all`], which does not wait if there is a failure already. The pending values then go on
    /// in the background.
    pub fn wait_all<'a, T: Clone + Send + Sync + 'static>(
        &self,
        values: impl IntoIterator<Item = &'a Value<T>, IntoIter: Clone>,
    ) -> Value<()> {
        let values = values.into_iter();
        let all = Value::wait_all(values.clone());
        if let Value::Failed(_) = all {
            // One by one, because one of them can have failed by now.
            values.for_each(|value| drop(self.drive(value.clone())));
        }
        all
    }

    /// Spawns the future as a task, and gives its result. That is a cancellation if the task was cancelled or
    /// panicked.
    fn spawn<T: Send + 'static>(
        &self,
        future: impl Future<Output = Outcome<T>> + Send + 'static,
    ) -> impl Future<Output = Outcome<T>> + Send + 'static {
        let (send, receive) = oneshot::channel();
        self.spawn_task(async move {
            let _ = send.send(future.await);
        });
        let scope = self.clone();
        async move { receive.await.unwrap_or_else(|_| Err(scope.cancellation())) }
    }

    /// Why the work of this scope was cancelled.
    pub fn cancellation(&self) -> Throwable {
        self.root().0.failure.get().cloned().unwrap_or_else(|| cancellation("The request was cancelled"))
    }

    /// Spawns the future on the dispatcher, as a task of this scope and of the scopes around it.
    /// A panic cancels the whole request.
    pub fn spawn_task(&self, future: impl Future<Output = ()> + Send + 'static) {
        let request = self.root().clone();
        // The request waits for the tasks of its parts, too.
        let running: Vec<_> = self.lineage().map(|scope| scope.0.tasks.token()).collect();
        let token = self.0.token.clone();
        self.0.dispatcher.spawn(async move {
            let _running = running;
            let guarded = AssertUnwindSafe(future).catch_unwind();
            if let Some(Err(payload)) = unless_cancelled(token, guarded).await {
                let failure = FatalCancellationException(PanicException::from_payload(payload));
                let _ = request.0.failure.set(Throwable::new(failure));
                request.0.token.cancel();
            }
        });
    }
}

/// A tracker for which waiting ends when it has no tasks.
fn closed_tracker() -> TaskTracker {
    let tasks = TaskTracker::new();
    tasks.close();
    tasks
}

/// Locks a mutex, also if a thread panicked while it held the lock.
fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Cancels a part whose caller was dropped before the part was done, and records its tasks for
/// `wait_for_cancelled_parts`. Holds `None` once the part is done.
struct CancelPartOnDrop(Option<RequestScope>);
impl Drop for CancelPartOnDrop {
    fn drop(&mut self) {
        if let Some(part) = &self.0 {
            lock(&part.root().0.cancelled_parts).push(part.0.tasks.clone());
            part.0.token.cancel();
        }
    }
}

/// The cancellation of a scope in which a task panicked. The panic is its cause.
#[derive(Debug, Clone)]
pub struct FatalCancellationException(Throwable);
impl fmt::Display for FatalCancellationException {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Fatal asynchronous failure. Cancelling request scope.")
    }
}
impl std::error::Error for FatalCancellationException {}
impl CortenQLException for FatalCancellationException {
    fn throwable_cause(&self) -> Option<&Throwable> {
        Some(&self.0)
    }
    fn is_cancellation(&self) -> bool {
        true
    }
}
