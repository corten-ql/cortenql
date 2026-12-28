//! Runs the tasks of a request, and tells when all of them wait.
//!
//! That moment is a tick. A data loader registers the dispatch of its batch for it, so a batch
//! has all the loads that the tasks made before they had to wait.
//!
//! All tasks of a request run inside the one future that [`NextTickDispatcher::run`] returns. When it has polled
//! every task that was woken and none of them can go on, all of them wait. Upstream counts the coroutines that are
//! queued or running on several threads instead.
use std::cell::RefCell;
use std::future::{poll_fn, Future};
use std::panic::AssertUnwindSafe;
use std::pin::pin;
use std::sync::atomic::{AtomicBool, Ordering::SeqCst};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::task::{Context, Poll, Wake, Waker};

use cortenql_errors::exceptions::InternalError;
use cortenql_errors::throwable::{PanicException, Throwable};
use futures_util::future::{select, BoxFuture, Either, FutureExt};
use futures_util::stream::{FuturesUnordered, StreamExt};
use futures_util::task::AtomicWaker;
use tokio_util::sync::CancellationToken;

/// How many tasks may finish before the request lets other work of its thread run.
const FINISHED_PER_POLL: usize = 128;

/// Runs tasks, and starts what is registered once all of them wait. Create one per request. Clones share the tasks.
#[derive(Clone, Default)]
pub struct NextTickDispatcher(Arc<Inner>);

/// What the clones of a dispatcher share.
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
    /// What starts at the next tick.
    next_tick: Vec<BoxFuture<'static, ()>>,
    /// Whether the request is over. Nothing is accepted then.
    has_ended: bool,
}

impl Inner {
    /// Locks the queues. Do not drop a task meanwhile, since that can call the dispatcher.
    fn queues(&self) -> MutexGuard<'_, Queues> {
        self.queues.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

thread_local! {
    /// The dispatcher whose tasks this thread is polling.
    static RUNNING: RefCell<Option<NextTickDispatcher>> = const { RefCell::new(None) };
}

/// Puts back the dispatcher that was current on this thread, also after a panic. Requests can be nested.
struct Restore(Option<NextTickDispatcher>);
impl Drop for Restore {
    fn drop(&mut self) {
        RUNNING.set(self.0.take());
    }
}

/// Drops what never ran when the request ends. It can refer to the request, which would then never be freed.
struct End<'a>(&'a Inner);
impl Drop for End<'_> {
    fn drop(&mut self) {
        let left = std::mem::replace(&mut *self.0.queues(), Queues { has_ended: true, ..Queues::default() });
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

impl NextTickDispatcher {
    /// Whether this thread is polling a task of this dispatcher.
    pub fn is_running_on_current_thread(&self) -> bool {
        RUNNING.with_borrow(|running| running.as_ref().is_some_and(|running| Arc::ptr_eq(&running.0, &self.0)))
    }

    /// Starts a task, which runs as a part of [`Self::run`]. Drops it if that is over.
    pub fn spawn(&self, task: impl Future<Output = ()> + Send + 'static) {
        let task = task.boxed();
        let mut queues = self.0.queues();
        if queues.has_ended {
            drop(queues);
            return;
        }
        queues.spawned.push(task);
        drop(queues);
        // Otherwise `run` looks for new tasks itself.
        if !self.is_running_on_current_thread() {
            self.0.waker.wake();
        }
    }

    /// Runs the tasks until `main` is done. Then drops those that are left. Call it once.
    pub async fn run<T>(&self, main: impl Future<Output = T>) -> T {
        // Dropped after the tasks, which can start others until then.
        let _end = End(&self.0);
        let mut main = pin!(main);
        let mut tasks = FuturesUnordered::new();
        let run = poll_fn(|cx| {
            self.0.waker.register(cx.waker());
            let _restore = Restore(RUNNING.replace(Some(self.clone())));
            let woken = Arc::new(Woken { is_woken: AtomicBool::new(false), request: cx.waker().clone() });
            let waker = Waker::from(woken.clone());
            let cx = &mut Context::from_waker(&waker);
            let mut finished = 0;
            loop {
                if let Poll::Ready(result) = main.as_mut().poll(cx) {
                    return Poll::Ready(result);
                }
                loop {
                    tasks.extend(std::mem::take(&mut self.0.queues().spawned));
                    if let Poll::Ready(Some(())) = tasks.poll_next_unpin(cx) {
                        finished += 1;
                    } else if self.0.queues().spawned.is_empty() {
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
                // All tasks wait, so this is a tick.
                let next_tick = std::mem::take(&mut self.0.queues().next_tick);
                if next_tick.is_empty() {
                    return Poll::Pending;
                }
                tasks.extend(next_tick);
            }
        });
        // Tokio makes a task that did a lot wait although it could go on. That would look like a tick.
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

/// Starts `callback` as a task of its own once all tasks of the running dispatcher wait. A panic in it is logged.
pub fn next_tick(callback: impl Future<Output = ()> + Send + 'static) -> Result<(), Throwable> {
    let dispatcher = RUNNING.with_borrow(Clone::clone);
    let dispatcher = dispatcher.ok_or_else(|| InternalError::new("Called next_tick outside of a request"))?;
    let callback = async move {
        if let Err(payload) = AssertUnwindSafe(callback).catch_unwind().await {
            log::error!("next tick failed: {}", PanicException::from_payload(payload));
        }
    };
    dispatcher.0.queues().next_tick.push(callback.boxed());
    Ok(())
}

/// Lets other tasks run without counting as suspended.
///
/// Use this in tracked tasks instead of `tokio::task::yield_now`, which postpones its
/// wake-up until the poll has ended. The task then looks suspended for a moment, so a tick
/// can start early and split a batch. The loaded values are the same either way.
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
