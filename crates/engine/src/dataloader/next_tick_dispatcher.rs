//! Tells when every task of a request is suspended, and runs the callbacks registered for that moment.
//!
//! That moment is a tick. A data loader registers the dispatch of its batch as a callback, so a batch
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
use std::sync::atomic::{AtomicU64, AtomicU8, AtomicUsize, Ordering::SeqCst};
use std::sync::{Arc, Mutex};
use std::task::{Context, Poll, Wake, Waker};

use cortenql_errors::exceptions::result_of_tenant_call_suspend;
use cortenql_errors::throwable::{IllegalStateException, Throwable};
use futures_util::future::BoxFuture;
use tokio::runtime::Handle;
use tokio::task::{AbortHandle, JoinHandle};

use crate::dataloader::next_tick_batch_queue::NextTickBatchQueue;
use crate::dataloader::next_tick_debug::NextTickDebug;
use crate::deferred::job::Job;
use crate::logging::logger;

/// A callback for the next tick.
pub type NextTickBlock = Box<dyn FnOnce(NextTickDispatchingContext) -> BoxFuture<'static, ()> + Send>;
/// Gets the failure of a callback.
pub type ExceptionHandler = Arc<dyn Fn(Throwable) + Send + Sync>;

/// Describes the tick that a batch was dispatched in.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct NextTickDispatchingContext {
    /// The number of the tick, counted from zero by its dispatcher.
    pub tick_index: u32,
    /// Measurements of the tick. `None` for a load with immediate dispatch.
    pub metadata: Option<NextTickMetadata>,
}

/// Measurements of one tick.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NextTickMetadata {
    /// The name of the dispatcher.
    pub dispatcher_name: String,
    /// The polls that were queued since the previous tick.
    pub num_dispatched_runnables: u64,
    /// The time from the first of these polls to the tick in nanoseconds, or -1 if there was none.
    pub total_tick_delay_ns: i64,
}

/// Counters for tests. They stay zero unless enabled.
#[derive(Default)]
struct Metrics {
    enabled: bool,
    flushes: AtomicU64,
    batch_rounds: AtomicU64,
}
impl Metrics {
    /// Adds one to `counter`, if enabled.
    fn count(&self, counter: &AtomicU64) {
        if self.enabled {
            counter.fetch_add(1, SeqCst);
        }
    }
}

/// The settings of a [`NextTickDispatcher`].
#[derive(Default)]
pub struct NextTickOptions {
    /// Gets the panics of next-tick callbacks. They are logged without one.
    pub exception_handler: Option<ExceptionHandler>,
    /// Whether flushes are counted.
    pub metrics_enabled: bool,
    /// Owns the callbacks. Cancel it when the request ends.
    pub parent_job: Option<Job>,
}

/// Runs tasks and calls the registered callbacks once all of them are suspended. Create one
/// per request. This creates no threads, since the tasks run on a Tokio runtime.
#[derive(Clone)]
pub struct NextTickDispatcher(Arc<Inner>);

/// What the clones of a dispatcher share.
struct Inner {
    /// Where the tasks run.
    runtime: Handle,
    /// Gets the failures of callbacks. Without one they are logged.
    exception_handler: Option<ExceptionHandler>,
    metrics: Arc<Metrics>,
    /// Owns the callbacks. Its cancellation clears the queue and aborts running callbacks.
    parent_job: Option<Job>,
    /// Measures the current tick.
    debug: NextTickDebug,
    /// Polls that are queued or running. Zero means that every task is suspended.
    counter: AtomicUsize,
    /// The callbacks for the next tick.
    queue: NextTickBatchQueue<NextTickBlock>,
    /// The callback tasks that may still run, so that a cancellation can abort them.
    callbacks: Mutex<Vec<AbortHandle>>,
}

thread_local! {
    /// The dispatcher whose task this thread is polling.
    static RUNNING: RefCell<Option<NextTickDispatcher>> = const { RefCell::new(None) };
}

impl NextTickDispatcher {
    /// Runs tasks on the current Tokio runtime. Panics outside of one.
    pub fn new(options: NextTickOptions) -> Self {
        let metrics = Metrics { enabled: options.metrics_enabled, ..Default::default() };
        Self::create(Handle::current(), options.exception_handler, Arc::new(metrics), options.parent_job)
    }

    /// An independent queue over the same runtime, sharing the metrics.
    #[cfg(test)]
    pub fn for_request(&self, parent_job: Job, exception_handler: ExceptionHandler) -> Self {
        let (runtime, metrics) = (self.0.runtime.clone(), self.0.metrics.clone());
        Self::create(runtime, Some(exception_handler), metrics, Some(parent_job))
    }

    /// A dispatcher that registers itself on `parent_job`, so that its cancellation stops the callbacks.
    fn create(
        runtime: Handle,
        exception_handler: Option<ExceptionHandler>,
        metrics: Arc<Metrics>,
        parent_job: Option<Job>,
    ) -> Self {
        let inner = Arc::new(Inner {
            runtime,
            exception_handler,
            metrics,
            parent_job,
            debug: NextTickDebug::new("NextTickDispatcher"),
            counter: AtomicUsize::new(0),
            queue: NextTickBatchQueue::default(),
            callbacks: Mutex::new(Vec::new()),
        });
        if let Some(job) = &inner.parent_job {
            let weak = Arc::downgrade(&inner);
            job.on_cancel(move |_| {
                if let Some(inner) = weak.upgrade() {
                    inner.queue.clear();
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

    /// Always zero unless metrics are enabled.
    #[cfg(test)]
    pub(crate) fn flush_count(&self) -> u64 {
        self.0.metrics.flushes.load(SeqCst)
    }
    /// Flushes that had callbacks to run. Always zero unless metrics are enabled.
    #[cfg(test)]
    pub(crate) fn batch_round_count(&self) -> u64 {
        self.0.metrics.batch_rounds.load(SeqCst)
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

    /// Calls `block` once every task is suspended. The block runs as a task of its own.
    pub fn next_tick(&self, block: NextTickBlock) {
        if !self.is_cancelled() {
            self.0.queue.enqueue(block);
        }
    }

    /// Whether the parent job was cancelled. Callbacks are then neither accepted nor run.
    fn is_cancelled(&self) -> bool {
        self.0.parent_job.as_ref().is_some_and(Job::is_cancelled)
    }

    /// Counts a poll that is queued or running.
    fn acquire(&self) {
        self.0.counter.fetch_add(1, SeqCst);
        self.0.debug.on_runnable_dispatch();
    }

    /// Ends a counted poll. If it was the last one, the next tick starts.
    fn release(&self) {
        if self.0.counter.fetch_sub(1, SeqCst) == 1 {
            self.flush();
        }
    }

    /// Starts a tick: takes the registered callbacks and spawns each as a tracked task. The failure of a
    /// callback goes to the exception handler, or to the log if there is none.
    fn flush(&self) {
        let inner = &self.0;
        inner.metrics.count(&inner.metrics.flushes);
        let (blocks, context) = inner.queue.flush(inner.debug.get_next_tick_metadata_and_reset());
        if blocks.is_empty() || self.is_cancelled() {
            return;
        }
        inner.metrics.count(&inner.metrics.batch_rounds);
        // Keep the tick open until all of its callbacks are queued.
        self.acquire();
        for block in blocks {
            let (context, handler) = (context.clone(), inner.exception_handler.clone());
            let task = self.spawn(async move {
                let run = async move {
                    block(context).await;
                    Ok(())
                };
                if let Err(e) = result_of_tenant_call_suspend(run).await {
                    match handler {
                        Some(handler) => handler(e),
                        None => logger::<NextTickDispatcher>().error(format!("next tick failed: {e}")),
                    }
                }
            });
            let mut callbacks = inner.callbacks();
            callbacks.retain(|c| !c.is_finished());
            callbacks.push(task.abort_handle());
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
    fn callbacks(&self) -> std::sync::MutexGuard<'_, Vec<AbortHandle>> {
        self.callbacks.lock().unwrap_or_else(|e| e.into_inner())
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

/// Whether work can start inline, within the poll that is already being counted.
#[cfg(test)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CoroutineStart {
    /// Start as a task of its own.
    Default,
    /// Start inline, inside the current poll.
    Undispatched,
}

/// Inline work must stay inside a poll that the same dispatcher tracks, or a tick could
/// start before it is done.
#[cfg(test)]
pub(crate) fn undispatched_start_if_running(dispatcher: Option<&NextTickDispatcher>) -> CoroutineStart {
    match dispatcher {
        Some(d) if d.is_running_on_current_thread() => CoroutineStart::Undispatched,
        _ => CoroutineStart::Default,
    }
}

/// Registers `block` with the dispatcher of the running task.
pub fn next_tick(block: NextTickBlock) -> Result<(), Throwable> {
    match NextTickDispatcher::current() {
        Some(dispatcher) => {
            dispatcher.next_tick(block);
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
