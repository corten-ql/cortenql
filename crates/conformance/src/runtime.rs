//! Runs a case and makes sure that the engine answers: without a panic, within a bound of virtual time and of
//! polls, and without blocking the thread.
use std::any::Any;
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::fmt;
use std::future::Future;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::pin::pin;
use std::sync::{Mutex, MutexGuard, Once, PoisonError};
use std::task::Poll;
use std::thread::ThreadId;
use std::time::{Duration, Instant};

use viaduct_conformance_model::case::Case;
use viaduct_conformance_model::normalize::Observed;
use viaduct_conformance_model::reference::{ErrorKind, Path};
use viaduct_engine::api::execution_result::{EngineExecutionResult, ExecutionResult};
use viaduct_engine::api::ExecutionInput;

use crate::adapter;
use crate::observe::Journal;

/// In virtual time, which only passes when nothing else can be done. A request that waits for something that
/// never happens reaches the bound at once.
const VIRTUAL_TIME: Duration = Duration::from_secs(600);
/// How often the future of a request may be polled.
const POLLS: usize = 1_000_000;
/// In real time, for a request that blocks its thread or never gives it back.
const REAL_TIME: Duration = Duration::from_secs(120);

/// Why there is no response.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NoAnswer {
    /// The engine could not be created, although the case is valid.
    NotBuilt(String),
    /// The execution failed as a whole.
    Failed(String),
    /// The engine panicked, also if it answered after that.
    Panicked(String),
    /// The request neither finished nor could make progress, or it was polled without end.
    Hangs(String),
}
impl fmt::Display for NoAnswer {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotBuilt(problem) => write!(f, "the engine is not built: {problem}"),
            Self::Failed(problem) => write!(f, "the engine gives no response: {problem}"),
            Self::Panicked(problem) => write!(f, "the engine panics: {problem}"),
            Self::Hangs(problem) => write!(f, "the engine does not answer: {problem}"),
        }
    }
}

/// Executes the request of the case on a new engine.
pub fn run(case: &Case) -> Result<Observed, NoAnswer> {
    run_document(case, &case.operation.to_document())
}
/// Executes another document instead of the one of the case.
pub fn run_document(case: &Case, document: &str) -> Result<Observed, NoAnswer> {
    without_panic(case, || run_unwatched(case, document))?
}
/// Calls a function about the case that should neither panic nor block the thread.
pub fn without_panic<T>(case: &Case, function: impl FnOnce() -> T) -> Result<T, NoAnswer> {
    let (result, panics) = while_watched(case, || catch_unwind(AssertUnwindSafe(function)));
    if !panics.is_empty() {
        return Err(NoAnswer::Panicked(panics.join("; ")));
    }
    result.map_err(|payload| NoAnswer::Panicked(message_of(&*payload)))
}

fn run_unwatched(case: &Case, document: &str) -> Result<Observed, NoAnswer> {
    let runtime = tokio::runtime::Builder::new_current_thread().enable_time().start_paused(true).build();
    let runtime = runtime.expect("a runtime can be created");
    let journal = Journal::default();
    let result = runtime.block_on(async {
        let engine = adapter::engine(case, journal.clone()).map_err(|e| NoAnswer::NotBuilt(format!("{e:?}")))?;
        let mut input = ExecutionInput::builder().operation_text(document).variables(case.variables.clone());
        if let Some(name) = &case.operation.operation_name {
            input = input.operation_name(name.clone());
        }
        let request = engine.execute(input.build().expect("the input is complete"), false);
        match within_bounds(request).await {
            Err(why) => Err(NoAnswer::Hangs(format!("{why}, after {:?}", journal.events()))),
            Ok(Err(error)) => Err(NoAnswer::Failed(format!("{error:?}"))),
            Ok(Ok(EngineExecutionResult::Complete(result))) => Ok(result),
            Ok(Ok(EngineExecutionResult::Incremental(_))) => {
                Err(NoAnswer::Failed("an incremental result was not asked for".into()))
            }
        }
    })?;
    Ok(observed(&result, &journal))
}

/// The output of the future, or why it has none.
async fn within_bounds<F: Future>(future: F) -> Result<F::Output, &'static str> {
    let mut future = pin!(tokio::time::timeout(VIRTUAL_TIME, future));
    let mut polls = 0;
    let bounded = std::future::poll_fn(|context| {
        polls += 1;
        if polls > POLLS {
            return Poll::Ready(Err("it is polled without end"));
        }
        future.as_mut().poll(context).map(|result| result.map_err(|_| "nothing wakes it"))
    });
    bounded.await
}

fn observed(result: &ExecutionResult, journal: &Journal) -> Observed {
    let data = result.is_data_present.then(|| result.data.clone().map_or(serde_json::Value::Null, Into::into));
    let mut errors: Vec<_> = result.errors.iter().map(adapter::classify).collect();
    if data.is_none() && !errors.is_empty() {
        // However many mistakes a rejected request has, it is rejected once.
        errors = vec![(Path::default(), ErrorKind::Request)];
    }
    let messages = result.errors.iter().map(|error| error.message.clone()).collect();
    Observed { data, errors, messages, journal: journal.events() }
}

// ------------------------------------------------------------------------------------ panics and time

/// The panics of threads that run no test. The engine should not have such threads.
static FOREIGN_PANICS: Mutex<Vec<String>> = Mutex::new(Vec::new());
/// The threads that run a case, since when, and which.
static RUNNING: Mutex<Option<HashMap<ThreadId, (Instant, Case)>>> = Mutex::new(None);
thread_local! {
    /// The panics of the case that this thread runs.
    static PANICS: RefCell<Option<Vec<String>>> = const { RefCell::new(None) };
    /// Whether this thread has run a case. Its other panics are those of a test that fails.
    static IS_TEST: Cell<bool> = const { Cell::new(false) };
}

/// Runs the function and gives the panics that happened during it, also those that something caught.
fn while_watched<T>(case: &Case, run: impl FnOnce() -> T) -> (T, Vec<String>) {
    static INSTALLED: Once = Once::new();
    INSTALLED.call_once(|| {
        install_panic_hook();
        std::thread::spawn(watch);
    });
    let id = std::thread::current().id();
    IS_TEST.set(true);
    PANICS.set(Some(Vec::new()));
    lock(&RUNNING).get_or_insert_default().insert(id, (Instant::now(), case.clone()));
    let result = run();
    lock(&RUNNING).get_or_insert_default().remove(&id);
    let mut panics = PANICS.take().unwrap_or_default();
    panics.append(&mut lock(&FOREIGN_PANICS));
    (result, panics)
}
fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

fn install_panic_hook() {
    let previous = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let place = info.location().map(ToString::to_string).unwrap_or_default();
        let message = format!("{} at {place}", message_of(info.payload()));
        let is_of_case = PANICS.with_borrow_mut(|panics| match panics {
            Some(panics) => {
                panics.push(message.clone());
                true
            }
            None => false,
        });
        if !is_of_case {
            if !IS_TEST.get() {
                lock(&FOREIGN_PANICS).push(message);
            }
            previous(info);
        }
    }));
}
fn message_of(payload: &(dyn Any + Send)) -> String {
    let text = payload.downcast_ref::<&str>().map(|text| (*text).to_owned());
    text.or_else(|| payload.downcast_ref::<String>().cloned()).unwrap_or_else(|| "no message".to_owned())
}

/// Ends the process if a case blocks its thread, since nothing else can.
fn watch() {
    loop {
        std::thread::sleep(Duration::from_secs(1));
        for (started, case) in lock(&RUNNING).iter().flat_map(HashMap::values) {
            if started.elapsed() > REAL_TIME {
                let case = case.to_json();
                eprintln!("the engine does not give back its thread for {REAL_TIME:?} with this case:\n{case}");
                std::process::abort();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use viaduct_conformance_model::gen::GenConfig;

    use super::*;

    #[test]
    fn caught_panics_are_seen() {
        let case = GenConfig::default().generate(1);
        let (_, panics) = while_watched(&case, || catch_unwind(|| panic!("oops")));
        assert!(matches!(&panics[..], [only] if only.starts_with("oops at ")), "{panics:?}");
        let (_, panics) = while_watched(&case, || ());
        assert!(panics.is_empty());
    }

    #[test]
    fn a_request_without_progress_is_seen() {
        let runtime = tokio::runtime::Builder::new_current_thread().enable_time().start_paused(true).build().unwrap();
        runtime.block_on(async {
            assert_eq!(Ok(5), within_bounds(async { 5 }).await);
            assert_eq!(Err("nothing wakes it"), within_bounds(std::future::pending::<()>()).await);
            let spins = std::future::poll_fn(|context| {
                context.waker().wake_by_ref();
                Poll::<()>::Pending
            });
            assert_eq!(Err("it is polled without end"), within_bounds(spins).await);
        });
    }
}
