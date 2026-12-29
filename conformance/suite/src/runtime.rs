//! Runs a case and makes sure that the engine answers: without a panic, within a bound of virtual time and of
//! polls, and without blocking the thread.
use std::any::Any;
use std::cell::{Cell, RefCell};
use std::collections::{HashMap, HashSet};
use std::fmt;
use std::future::Future;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::pin::pin;
use std::sync::{Arc, Mutex, MutexGuard, Once, PoisonError};
use std::task::Poll;
use std::thread::ThreadId;
use std::time::{Duration, Instant};

use cortenql_conformance_model::case::Case;
use cortenql_conformance_model::normalize::{Event, Observed};
use cortenql_conformance_model::reference::{ErrorKind, Path};
use cortenql_engine::api::engine::Engine;
use cortenql_engine::api::engine_schema::EngineSchema;
use cortenql_engine::api::execution_result::{
    EngineExecutionResult, ExecutionResult, IncrementalEntry, IncrementalUpdate, PendingEntry,
};
use cortenql_engine::api::graphql_error::GraphQLError;
use cortenql_engine::api::resolver_error::PathSegment;
use cortenql_engine::api::result_path::ResultPath;
use cortenql_engine::api::schema_id::SchemaId;
use cortenql_engine::api::ExecutionInput;
use cortenql_errors::error::Error;
use futures_util::StreamExt;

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
    /// Something of the request is left after its end.
    Leaks(String),
    /// The parts of an incremental response do not fit together.
    WrongDelivery(String),
    /// The request neither finished nor could make progress, or it was polled without end.
    Hangs(String),
}
impl fmt::Display for NoAnswer {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotBuilt(problem) => write!(f, "the engine is not built: {problem}"),
            Self::Failed(problem) => write!(f, "the engine gives no response: {problem}"),
            Self::Panicked(problem) => write!(f, "the engine panics: {problem}"),
            Self::Leaks(problem) => write!(f, "the engine does not let go of the request: {problem}"),
            Self::WrongDelivery(problem) => write!(f, "the incremental response is wrong: {problem}"),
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
    on_one_thread(async { Service::new(case)?.answer(case, document).await })
}
/// Runs the future in virtual time. Nothing may be left of it at the end.
pub fn on_one_thread<T>(future: impl Future<Output = Result<T, NoAnswer>>) -> Result<T, NoAnswer> {
    let runtime = tokio::runtime::Builder::new_current_thread().enable_time().start_paused(true).build();
    runtime.expect("a runtime can be created").block_on(async {
        let result = future.await?;
        let tasks = tokio::runtime::Handle::current().metrics().num_alive_tasks();
        if tasks > 0 {
            return Err(NoAnswer::Leaks(format!("{tasks} tasks are still there")));
        }
        Ok(result)
    })
}

/// Stops the runtime while it runs the request of the case, as when a server is shut down. That must end. Finding 025
/// is about what can be left.
pub fn stopped(case: &Case, turns: usize) -> Result<(), NoAnswer> {
    let runtime = tokio::runtime::Builder::new_current_thread().enable_time().start_paused(true).build();
    let runtime = runtime.expect("a runtime can be created");
    let (service, case) = (Service::new(case)?, case.clone());
    let request = async move {
        service.request(&case, &case.operation.to_document(), &Journal::default(), false).await.map(drop)
    };
    runtime.block_on(async {
        tokio::spawn(request);
        for _ in 0..turns {
            tokio::task::yield_now().await;
        }
    });
    drop(runtime);
    Ok(())
}

fn not_built(error: Error) -> NoAnswer {
    NoAnswer::NotBuilt(format!("{error:?}"))
}

/// An engine that answers requests.
pub struct Service(Arc<dyn Engine>);
impl Service {
    /// The one that has the resolvers of the case.
    pub fn new(case: &Case) -> Result<Self, NoAnswer> {
        let schema = adapter::schema(case).map_err(not_built)?;
        Self::for_clients(case, schema.clone(), schema)
    }
    /// The same with another full schema, for clients that see `visible`.
    pub fn for_clients(case: &Case, schema: EngineSchema, visible: EngineSchema) -> Result<Self, NoAnswer> {
        adapter::engine(case, schema, visible).map(Self).map_err(not_built)
    }
    fn request<'a>(
        &'a self,
        case: &Case,
        document: &str,
        journal: &Journal,
        is_incremental: bool,
    ) -> impl Future<Output = Result<EngineExecutionResult, Error>> + Send + 'a {
        let input = ExecutionInput::builder()
            .schema_id(SchemaId::Base)
            .operation_text(document)
            .variables(case.variables.clone());
        let mut input = input.request_context(Arc::new(journal.clone()));
        if let Some(name) = &case.operation.operation_name {
            input = input.operation_name(name.clone());
        }
        self.0.execute(input.build().expect("the input is complete"), is_incremental)
    }
    /// Sends the request of the case with this document. Nothing of it may be left after the answer.
    pub async fn answer(&self, case: &Case, document: &str) -> Result<Observed, NoAnswer> {
        let journal = Journal::default();
        let observed = match within_bounds(self.request(case, document, &journal, false)).await {
            Err(why) => return Err(NoAnswer::Hangs(format!("{why}, after {:?}", journal.events()))),
            Ok(Err(error)) => return Err(NoAnswer::Failed(format!("{error:?}"))),
            Ok(Ok(EngineExecutionResult::Complete(result))) => observed(&result, &journal),
            Ok(Ok(_)) => {
                return Err(NoAnswer::Failed("several results were not asked for".into()));
            }
        };
        released(&journal).await?;
        Ok(observed)
    }
    /// The whole response to the case as clients get it, and what was called.
    pub async fn response(&self, case: &Case) -> Result<(serde_json::Value, Vec<Event>), NoAnswer> {
        let journal = Journal::default();
        let result = within_bounds(self.request(case, &case.operation.to_document(), &journal, false)).await;
        let result = result.map_err(|why| NoAnswer::Hangs(why.to_owned()))?;
        let result = result.map_err(|error| NoAnswer::Failed(format!("{error:?}")))?;
        Ok((result.to_specification().into(), journal.events()))
    }
    /// Whether nothing is left of the request of the case once it has been answered. With several threads that can
    /// need some real time, at most `patience`.
    pub async fn frees(&self, case: &Case, patience: Duration) -> bool {
        let journal = Journal::default();
        let result = within_bounds(self.request(case, &case.operation.to_document(), &journal, false)).await;
        assert!(result.is_ok_and(|result| result.is_ok()), "there is no answer");
        for _ in 0..100 {
            tokio::task::yield_now().await;
        }
        if journal.is_used() {
            tokio::time::sleep(patience).await;
        }
        !journal.is_used()
    }
    /// Sends the request and gives it up after it was polled this often. Says whether it was still running. After
    /// that nothing may start, and nothing may be left.
    pub async fn cancel(&self, case: &Case, mut polls: usize) -> Result<bool, NoAnswer> {
        let journal = Journal::default();
        let mut request = Box::pin(self.request(case, &case.operation.to_document(), &journal, false));
        let stopped = std::future::poll_fn(|context| {
            if polls == 0 {
                return Poll::Ready(true);
            }
            polls -= 1;
            request.as_mut().poll(context).map(|_| false)
        });
        let is_stopped = within_bounds(stopped).await.map_err(|why| NoAnswer::Hangs(why.to_owned()))?;
        let starts = |events: &[Event]| events.iter().filter(|event| matches!(event, Event::Start { .. })).count();
        let before = starts(&journal.events());
        drop(request);
        released(&journal).await?;
        let events = journal.events();
        if starts(&events) > before {
            return Err(NoAnswer::Leaks(format!("something starts after the request was given up: {events:?}")));
        }
        Ok(is_stopped)
    }
    /// Sends the request with a document that has `@defer`, and puts the parts together as a client does. With
    /// `payloads` it only takes so many of them. Gives what it has and the number of payloads after the first one.
    pub async fn deferred(
        &self,
        case: &Case,
        document: &str,
        payloads: Option<usize>,
    ) -> Result<(Observed, usize), NoAnswer> {
        let journal = Journal::default();
        let hangs = |why: &str| NoAnswer::Hangs(format!("{why}, after {:?}", journal.events()));
        let result = within_bounds(self.request(case, document, &journal, true)).await.map_err(hangs)?;
        let result = result.map_err(|error| NoAnswer::Failed(format!("{error:?}")))?;
        let mut client = Client::new(observed(result.result(), &journal));
        let mut count = 0;
        if let EngineExecutionResult::Incremental(incremental) = result {
            client.announce(&incremental.pending)?;
            client.has_next = incremental.has_next;
            let mut updates = incremental.into_updates();
            while payloads.is_none_or(|payloads| count < payloads) {
                let update = within_bounds(updates.next()).await.map_err(hangs)?;
                let Some(update) = update else { break };
                client.receive(update.map_err(|error| NoAnswer::Failed(format!("{error:?}")))?)?;
                count += 1;
            }
        }
        if payloads.is_none() {
            client.finish()?;
        }
        released(&journal).await?;
        Ok((Observed { journal: journal.events(), ..client.observed }, count))
    }
    /// Sends the subscription of the case and takes at most `count` results. Then nothing of it may be left.
    pub async fn subscribe(&self, case: &Case, count: usize) -> Result<Subscription, NoAnswer> {
        let journal = Journal::default();
        let hangs = |why: &str| NoAnswer::Hangs(format!("{why}, after {:?}", journal.events()));
        let fails = |error: Error| NoAnswer::Failed(format!("{error:?}"));
        let document = case.operation.to_document();
        let result = within_bounds(self.request(case, &document, &journal, true)).await.map_err(hangs)?;
        let subscription = match result.map_err(fails)? {
            EngineExecutionResult::Subscription(results) => {
                let mut results = results.take(count);
                let (start, mut responses) = (journal.events(), Vec::new());
                let mut seen = start.len();
                while let Some(result) = within_bounds(results.next()).await.map_err(hangs)? {
                    // What nobody waits for belongs to this event too.
                    tokio::time::sleep(Duration::from_secs(1)).await;
                    let mut response = observed(&result.map_err(fails)?, &journal);
                    let before = std::mem::replace(&mut seen, response.journal.len());
                    response.journal.drain(..before);
                    responses.push(response);
                }
                Subscription::Started { start, responses }
            }
            EngineExecutionResult::Complete(result) => Subscription::Refused(observed(&result, &journal)),
            EngineExecutionResult::Incremental(_) => return wrong("a subscription has parts".into()),
        };
        released(&journal).await?;
        Ok(subscription)
    }
}

/// What a client gets for a subscription.
#[derive(Debug)]
pub enum Subscription {
    /// An ordinary response, since it did not start.
    Refused(Observed),
    /// It started.
    Started {
        /// What was called before the first event.
        start: Vec<Event>,
        /// The response to each event, with its own calls.
        responses: Vec<Observed>,
    },
}

/// Waits until everything that had the journal is gone. What was cancelled may need a moment.
async fn released(journal: &Journal) -> Result<(), NoAnswer> {
    for turn in 0..5000 {
        if !journal.is_used() {
            let events = journal.events();
            let ends = events.iter().filter(|event| matches!(event, Event::End { .. })).count();
            return match ends * 2 == events.len() {
                true => Ok(()),
                false => Err(NoAnswer::Leaks(format!("a call has not ended: {events:?}"))),
            };
        }
        if turn < 100 {
            tokio::task::yield_now().await;
        } else {
            // With several threads, the one that has the rest of the request needs real time.
            tokio::time::sleep(Duration::from_millis(1)).await;
        }
    }
    Err(NoAnswer::Leaks("something still has the context of the request".into()))
}

/// What a client has received of an incremental response.
struct Client {
    observed: Observed,
    /// The work that was announced and has not ended.
    open: HashMap<String, PendingEntry>,
    known: HashSet<String>,
    has_next: bool,
}
impl Client {
    fn new(observed: Observed) -> Self {
        Self { observed, open: HashMap::new(), known: HashSet::new(), has_next: false }
    }
    fn announce(&mut self, pending: &[PendingEntry]) -> Result<(), NoAnswer> {
        for entry in pending {
            if !self.known.insert(entry.id.clone()) {
                return wrong(format!("{entry:?} is announced twice"));
            }
            self.open.insert(entry.id.clone(), entry.clone());
        }
        Ok(())
    }
    fn receive(&mut self, update: IncrementalUpdate) -> Result<(), NoAnswer> {
        if !self.has_next {
            return wrong(format!("there is a payload after the last one: {update:?}"));
        }
        self.has_next = update.has_next;
        self.announce(&update.pending)?;
        for IncrementalEntry::Object { id, data, errors, sub_path } in update.incremental {
            let Some(group) = self.open.get(&id) else { return wrong(format!("{id} gives data but is not open")) };
            let path = group.path.to_vec().into_iter().chain(sub_path.iter().flat_map(ResultPath::to_vec));
            let data_so_far: Option<&mut serde_json::Value> = self.observed.data.as_mut();
            let target = path.fold(data_so_far, |target: Option<&mut serde_json::Value>, segment| match segment {
                PathSegment::Key(key) => target?.get_mut(key),
                PathSegment::Index(index) => target?.get_mut(index),
            });
            let Some(target) = target.and_then(serde_json::Value::as_object_mut) else {
                return wrong(format!("there is no object for {data:?}"));
            };
            for (key, value) in data {
                if target.insert(key.clone(), value).is_some() {
                    return wrong(format!("{key} is delivered twice"));
                }
            }
            self.add(&errors);
        }
        for entry in update.completed {
            if self.open.remove(&entry.id).is_none() {
                return wrong(format!("{} ends but is not open", entry.id));
            }
            self.add(&entry.errors);
        }
        Ok(())
    }
    fn add(&mut self, errors: &[GraphQLError]) {
        self.observed.errors.extend(errors.iter().map(adapter::classify));
        self.observed.messages.extend(errors.iter().map(|error| error.message.clone()));
    }
    fn finish(&self) -> Result<(), NoAnswer> {
        match self.has_next || !self.open.is_empty() {
            true => wrong(format!("the last payload is missing: {:?}", self.open)),
            false => Ok(()),
        }
    }
}
fn wrong<T>(problem: String) -> Result<T, NoAnswer> {
    Err(NoAnswer::WrongDelivery(problem))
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
    use cortenql_conformance_model::gen::GenConfig;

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
