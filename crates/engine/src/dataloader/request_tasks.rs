//! Runs the tasks of a request, and tells when all of them wait.
//!
//! A data loader starts its batch at that moment, so a batch has all the loads that the tasks made before they had to
//! wait.
//!
//! All tasks of a request run inside the one future that [`RequestTasks::run`] returns. When it has polled
//! every task that was woken and none of them can go on, all of them wait.
use std::cell::RefCell;
use std::future::{poll_fn, Future};
use std::panic::AssertUnwindSafe;
use std::pin::pin;
use std::sync::atomic::{AtomicBool, Ordering::SeqCst};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::task::{Context, Poll, Wake, Waker};

use cortenql_errors::error::{Error, PanicError};
use cortenql_errors::types::InternalError;
use futures_util::future::{select, BoxFuture, Either, FutureExt};
use futures_util::stream::{FuturesUnordered, StreamExt};
use futures_util::task::AtomicWaker;
use tokio_util::sync::CancellationToken;

/// How many tasks may finish before the request lets other work of its thread run.
const FINISHED_PER_POLL: usize = 128;

/// The tasks of one request. Clones share them.
#[derive(Clone, Default)]
pub struct RequestTasks {
    inner: Arc<Inner>,
}

/// What the clones share.
#[derive(Default)]
struct Inner {
    queues: Mutex<Queues>,
    /// Wakes the future that runs the tasks.
    waker: AtomicWaker,
}

#[derive(Default)]
struct Queues {
    /// Tasks that were not polled yet.
    spawned: Vec<BoxFuture<'static, ()>>,
    /// What starts once all tasks wait.
    when_all_wait: Vec<BoxFuture<'static, ()>>,
    /// Whether the request is over. Nothing is accepted then.
    has_ended: bool,
}

impl Inner {
    /// Locks the queues. Do not drop a task meanwhile, since that can use the queues.
    fn queues(&self) -> MutexGuard<'_, Queues> {
        self.queues.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

thread_local! {
    /// The request whose tasks this thread is polling.
    static RUNNING: RefCell<Option<RequestTasks>> = const { RefCell::new(None) };
}

/// Puts back the request that was current on this thread, also after a panic. Requests can be nested.
struct Restore {
    before: Option<RequestTasks>,
}
impl Drop for Restore {
    fn drop(&mut self) {
        RUNNING.set(self.before.take());
    }
}

/// Drops what never ran when the request ends. It can refer to the request, which would then never be freed.
struct End<'a> {
    tasks: &'a Inner,
}
impl Drop for End<'_> {
    fn drop(&mut self) {
        let left = std::mem::replace(&mut *self.tasks.queues(), Queues { has_ended: true, ..Queues::default() });
        drop(left);
    }
}

/// Passes a wake-up on, and remembers it.
struct Woken {
    is_woken: AtomicBool,
    request: Waker,
}
impl Wake for Woken {
    fn wake(self: Arc<Self>) {
        self.wake_by_ref();
    }
    fn wake_by_ref(self: &Arc<Self>) {
        self.is_woken.store(true, SeqCst);
        self.request.wake_by_ref();
    }
}

impl RequestTasks {
    /// Whether this thread is polling a task of this request.
    pub fn is_running_on_current_thread(&self) -> bool {
        RUNNING.with_borrow(|running| running.as_ref().is_some_and(|running| Arc::ptr_eq(&running.inner, &self.inner)))
    }

    /// Starts a task, which runs as a part of [`Self::run`]. Drops it if that is over.
    pub fn spawn(&self, task: impl Future<Output = ()> + Send + 'static) {
        let task = task.boxed();
        let mut queues = self.inner.queues();
        if queues.has_ended {
            drop(queues);
            return;
        }
        queues.spawned.push(task);
        drop(queues);
        // Otherwise `run` looks for new tasks itself.
        if !self.is_running_on_current_thread() {
            self.inner.waker.wake();
        }
    }

    /// Runs the tasks until `main` is done. Then drops those that are left. Call it once.
    pub async fn run<T>(&self, main: impl Future<Output = T>) -> T {
        // Dropped after the tasks, which can start others until then.
        let _end = End { tasks: &self.inner };
        let mut main = pin!(main);
        let mut tasks = FuturesUnordered::new();
        let run = poll_fn(|cx| {
            self.inner.waker.register(cx.waker());
            let _restore = Restore { before: RUNNING.replace(Some(self.clone())) };
            let woken = Arc::new(Woken { is_woken: AtomicBool::new(false), request: cx.waker().clone() });
            let waker = Waker::from(woken.clone());
            let cx = &mut Context::from_waker(&waker);
            let mut finished = 0;
            loop {
                if let Poll::Ready(result) = main.as_mut().poll(cx) {
                    return Poll::Ready(result);
                }
                loop {
                    tasks.extend(std::mem::take(&mut self.inner.queues().spawned));
                    if let Poll::Ready(Some(())) = tasks.poll_next_unpin(cx) {
                        finished += 1;
                    } else if self.inner.queues().spawned.is_empty() {
                        break;
                    }
                    if finished == FINISHED_PER_POLL {
                        cx.waker().wake_by_ref();
                        return Poll::Pending;
                    }
                }
                // Something can go on. The wake-up was passed on, so there is another poll.
                if woken.is_woken.load(SeqCst) {
                    return Poll::Pending;
                }
                // All tasks wait.
                let registered = std::mem::take(&mut self.inner.queues().when_all_wait);
                if registered.is_empty() {
                    return Poll::Pending;
                }
                tasks.extend(registered);
            }
        });
        // Tokio makes a task that did a lot wait although it could go on. That would look as if it waited.
        tokio::task::unconstrained(run).await
    }
}

/// Runs the future until the token is cancelled. Gives `None` then.
///
/// Work that was cancelled does not get another poll. The `run_until_cancelled` of the token polls the future
/// first, so a task that waits for another cancelled one could still react to its failure.
pub async fn unless_cancelled<T>(token: CancellationToken, future: impl Future<Output = T>) -> Option<T> {
    match select(pin!(token.cancelled()), pin!(future)).await {
        Either::Left(_) => None,
        Either::Right((result, _)) => Some(result),
    }
}

/// Starts `callback` as a task of its own once all tasks of the running request wait. A panic in it is logged.
pub fn when_all_wait(callback: impl Future<Output = ()> + Send + 'static) -> Result<(), Error> {
    let request = RUNNING.with_borrow(Clone::clone);
    let request = request.ok_or_else(|| InternalError::new("Called when_all_wait outside of a request"))?;
    let callback = async move {
        if let Err(payload) = AssertUnwindSafe(callback).catch_unwind().await {
            log::error!("A task that waited for the others failed: {}", PanicError::from_payload(payload));
        }
    };
    request.inner.queues().when_all_wait.push(callback.boxed());
    Ok(())
}

/// Lets other tasks run without counting as waiting.
///
/// Use this in tracked tasks instead of `tokio::task::yield_now`, which postpones its
/// wake-up until the poll has ended. The task then looks as if it waited for a moment, so a batch
/// can start early and be split. The loaded values are the same either way.
#[cfg(test)]
pub async fn yield_now() {
    let mut yielded = false;
    std::future::poll_fn(|cx| {
        if std::mem::replace(&mut yielded, true) {
            return Poll::Ready(());
        }
        cx.waker().wake_by_ref();
        Poll::Pending
    })
    .await;
}
