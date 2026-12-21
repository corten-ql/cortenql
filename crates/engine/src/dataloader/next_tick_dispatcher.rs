//! Tells when every task of a request is suspended, and runs what was registered for that moment.
//!
//! That moment is a tick. A data loader registers the dispatch of its batch for it, so a batch
//! has all the loads that the tasks made before they had to wait.
// Ported from core/shared/dataloader/src/main/kotlin/viaduct/dataloader/NextTickDispatcher.kt
//
// Upstream wraps a coroutine dispatcher and counts the runnables that are queued or running.
// When the count drops to zero every coroutine is suspended, so the next tick starts. Here
// the unit is one poll of a task: waking a task queues it and the end of its poll finishes
// it. The kill switch that selected an older queueing path is gone with the flag manager.
use std::cell::RefCell;
use std::fmt;
use std::future::Future;
use std::pin::Pin;
use std::sync::atomic::{AtomicU8, AtomicUsize, Ordering::SeqCst};
use std::sync::{Arc, Mutex, MutexGuard};
use std::task::{Context, Poll, Wake, Waker};

use cortenql_errors::exceptions::result_of_tenant_call_async;
use cortenql_errors::throwable::{IllegalStateException, Throwable};
use futures_util::future::{BoxFuture, FutureExt};
use tokio::runtime::Handle;
use tokio::task::{AbortHandle, JoinHandle};

use crate::deferred::job::Job;

/// Runs tasks and starts what is registered once all of them are suspended. Create one
/// per request. This creates no threads, since the tasks run on a Tokio runtime.
#[derive(Clone)]
pub struct NextTickDispatcher(Arc<Inner>);

/// What the clones of a dispatcher share.
struct Inner {
    /// Where the tasks run.
    runtime: Handle,
    /// Owns the callbacks. Its cancellation clears the queue and aborts running callbacks.
    parent_job: Option<Job>,
    /// Polls that are queued or running. Zero means that every task is suspended.
    counter: AtomicUsize,
    /// The callbacks for the next tick.
    queue: Mutex<Vec<BoxFuture<'static, ()>>>,
    /// The callback tasks that may still run, so that a cancellation can abort them.
    callbacks: Mutex<Vec<AbortHandle>>,
}

thread_local! {
    /// The dispatcher whose task this thread is polling.
    static RUNNING: RefCell<Option<NextTickDispatcher>> = const { RefCell::new(None) };
}

impl NextTickDispatcher {
    /// Runs tasks on the current Tokio runtime. Panics outside of one.
    ///
    /// Cancelling `parent_job` drops the callbacks, also those that have started. Cancel it when the request ends.
    pub fn new(parent_job: Option<Job>) -> Self {
        let (runtime, counter) = (Handle::current(), AtomicUsize::new(0));
        let inner =
            Arc::new(Inner { runtime, parent_job, counter, queue: Mutex::default(), callbacks: Mutex::default() });
        if let Some(job) = &inner.parent_job {
            let weak = Arc::downgrade(&inner);
            job.on_cancel(move |_| {
                if let Some(inner) = weak.upgrade() {
                    let dropped = std::mem::take(&mut *inner.queue());
                    drop(dropped);
                    let running = std::mem::take(&mut *inner.callbacks());
                    running.iter().for_each(AbortHandle::abort);
                }
            });
        }
        Self(inner)
    }

    /// The dispatcher whose task is being polled on this thread.
    pub fn current() -> Option<Self> {
        RUNNING.with_borrow(Clone::clone)
    }

    /// Whether this thread is polling a task of this dispatcher.
    pub fn is_running_on_current_thread(&self) -> bool {
        Self::current().is_some_and(|d| Arc::ptr_eq(&d.0, &self.0))
    }

    /// Starts a task that this dispatcher tracks.
    pub fn spawn<F>(&self, future: F) -> JoinHandle<F::Output>
    where
        F: Future + Send + 'static,
        F::Output: Send + 'static,
    {
        self.acquire();
        let run = Arc::new(Run { dispatcher: self.clone(), phase: AtomicU8::new(QUEUED), waker: Mutex::new(None) });
        self.0.runtime.spawn(Tracked { run, future: Box::pin(future) })
    }

    /// Starts `callback` as a task of its own once every task is suspended.
    pub fn next_tick(&self, callback: impl Future<Output = ()> + Send + 'static) {
        if !self.is_cancelled() {
            self.0.queue().push(callback.boxed());
        }
    }

    /// Whether the parent job was cancelled. Callbacks are then neither accepted nor run.
    fn is_cancelled(&self) -> bool {
        self.0.parent_job.as_ref().is_some_and(Job::is_cancelled)
    }

    /// Counts a poll that is queued or running.
    fn acquire(&self) {
        self.0.counter.fetch_add(1, SeqCst);
    }

    /// Ends a counted poll. If it was the last one, the next tick starts.
    fn release(&self) {
        if self.0.counter.fetch_sub(1, SeqCst) == 1 {
            self.flush();
        }
    }

    /// Starts a tick: takes the registered callbacks and spawns each as a tracked task. A panic in one of
    /// them is logged.
    fn flush(&self) {
        let inner = &self.0;
        let callbacks = std::mem::take(&mut *inner.queue());
        if callbacks.is_empty() || self.is_cancelled() {
            return;
        }
        // Keep the tick open until all of its callbacks are queued.
        self.acquire();
        for callback in callbacks {
            let task = self.spawn(async move {
                if let Err(failure) = result_of_tenant_call_async(callback.map(Ok)).await {
                    log::error!("next tick failed: {failure}");
                }
            });
            let mut running = inner.callbacks();
            running.retain(|c| !c.is_finished());
            running.push(task.abort_handle());
        }
        if self.is_cancelled() {
            // Cancelled while spawning, so the handler above may have missed some.
            inner.callbacks().drain(..).for_each(|c| c.abort());
        }
        self.release();
    }
}

impl Inner {
    /// Locks the list of callback tasks.
    fn callbacks(&self) -> MutexGuard<'_, Vec<AbortHandle>> {
        self.callbacks.lock().unwrap_or_else(|e| e.into_inner())
    }
    /// Locks the callbacks for the next tick.
    fn queue(&self) -> MutexGuard<'_, Vec<BoxFuture<'static, ()>>> {
        self.queue.lock().unwrap_or_else(|e| e.into_inner())
    }
}

impl fmt::Debug for NextTickDispatcher {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "NextTickDispatcher(running={})", self.0.counter.load(SeqCst))
    }
}

/// Suspended, and not counted.
const IDLE: u8 = 0;
/// Waiting for a poll that is counted.
const QUEUED: u8 = 1;
/// Being polled, which is counted.
const RUNNING_NOW: u8 = 2;
/// Being polled, and woken again meanwhile. Both are counted.
const RUNNING_WOKEN: u8 = 3;
/// Finished or dropped. Nothing is counted any more.
const DONE: u8 = 4;

/// The waker of a tracked task, which keeps the dispatcher's count.
struct Run {
    /// The dispatcher that counts the polls of the task.
    dispatcher: NextTickDispatcher,
    /// One of `IDLE`, `QUEUED`, `RUNNING_NOW`, `RUNNING_WOKEN` and `DONE`.
    phase: AtomicU8,
    /// The runtime's waker from the latest poll.
    waker: Mutex<Option<Waker>>,
}

impl Run {
    /// Remembers the waker of the runtime for the next wake-up.
    fn set_waker(&self, waker: &Waker) {
        let mut slot = self.waker.lock().unwrap_or_else(|e| e.into_inner());
        match &mut *slot {
            Some(old) => old.clone_from(waker),
            None => *slot = Some(waker.clone()),
        }
    }
}

impl Wake for Run {
    fn wake(self: Arc<Self>) {
        self.wake_by_ref();
    }
    fn wake_by_ref(self: &Arc<Self>) {
        loop {
            let (from, to) = match self.phase.load(SeqCst) {
                IDLE => (IDLE, QUEUED),
                RUNNING_NOW => (RUNNING_NOW, RUNNING_WOKEN),
                _ => return,
            };
            // Count first. Otherwise the running poll could end in between, find nothing
            // else counted and start the next tick too early.
            self.dispatcher.acquire();
            if self.phase.compare_exchange(from, to, SeqCst, SeqCst).is_ok() {
                let waker = self.waker.lock().unwrap_or_else(|e| e.into_inner()).clone();
                if let Some(waker) = waker {
                    waker.wake();
                }
                return;
            }
            self.dispatcher.release();
        }
    }
}

/// A task whose polls its dispatcher counts.
struct Tracked<F> {
    run: Arc<Run>,
    future: Pin<Box<F>>,
}

/// Ends the current poll, also when it panics.
struct EndPoll<'a> {
    /// The task that is being polled.
    run: &'a Run,
    /// The dispatcher that was current on this thread before the poll.
    previous: Option<NextTickDispatcher>,
    /// Whether the future finished in this poll.
    ready: bool,
}
impl Drop for EndPoll<'_> {
    fn drop(&mut self) {
        RUNNING.set(self.previous.take());
        let phase = &self.run.phase;
        if self.ready {
            if phase.swap(DONE, SeqCst) == RUNNING_WOKEN {
                self.run.dispatcher.release();
            }
        } else if phase.compare_exchange(RUNNING_NOW, IDLE, SeqCst, SeqCst).is_err() {
            // Woken during the poll, so the runtime will poll again.
            phase.store(QUEUED, SeqCst);
        }
        self.run.dispatcher.release();
    }
}

impl<F: Future> Future for Tracked<F> {
    type Output = F::Output;
    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<F::Output> {
        let this = &mut *self;
        let run = &this.run;
        run.set_waker(cx.waker());
        if run.phase.swap(RUNNING_NOW, SeqCst) == IDLE {
            // The runtime may poll without a wake-up.
            run.dispatcher.acquire();
        }
        let previous = RUNNING.replace(Some(run.dispatcher.clone()));
        let mut end = EndPoll { run, previous, ready: false };
        let waker = Waker::from(run.clone());
        let poll = this.future.as_mut().poll(&mut Context::from_waker(&waker));
        end.ready = poll.is_ready();
        poll
    }
}

/// An aborted task must not leave its queued poll counted.
impl<F> Drop for Tracked<F> {
    fn drop(&mut self) {
        if self.run.phase.swap(DONE, SeqCst) == QUEUED {
            self.run.dispatcher.release();
        }
    }
}

/// Starts `callback` at the next tick of the running task's dispatcher.
pub fn next_tick(callback: impl Future<Output = ()> + Send + 'static) -> Result<(), Throwable> {
    match NextTickDispatcher::current() {
        Some(dispatcher) => {
            dispatcher.next_tick(callback);
            Ok(())
        }
        None => Err(IllegalStateException::new(
            "Called nextTick outside of a NextTickDispatcher. Only NextTickDispatcher supports \
             the nextTick function.",
        )
        .into()),
    }
}

/// Lets other tasks run without counting as suspended. Kotlin: `yield()`.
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
