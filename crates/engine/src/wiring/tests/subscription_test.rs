use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering::SeqCst};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use futures_channel::mpsc;
use futures_util::future::FutureExt;
use futures_util::stream::StreamExt;
use serde_json::{json, Value};

use super::harness::*;
use crate::api::engine_value::EngineValue;
use crate::api::event_source::EventSource;
use crate::api::execution_result::{EngineExecutionResult, ExecutionResult, SubscriptionResults};
use crate::api::schema_id::SchemaId;
use crate::api::ExecutionInput;
use crate::runtime::instrumentation::{Call, ExecuteRequest, Instrumentation};

const SDL: &str = "extend type Query { empty: Int current: Book }
    type Book implements Node { id: ID! title: String }
    extend type Subscription { bookChanged(id: ID!): Book! count(from: Int): Int! broken: Int plain: Int missing: Int
        shared: Book }";

/// Books with a new title each time that one is loaded, and a way to send events.
#[derive(Clone, Default)]
struct Books {
    /// The other end of the events, for each subscription that started.
    started: Arc<Mutex<Vec<mpsc::UnboundedSender<Outcome<EngineValue>>>>>,
    loads: Arc<AtomicUsize>,
    is_denied: Arc<AtomicBool>,
}
impl Books {
    fn runner(&self, change: impl FnOnce(Module) -> Module) -> Runner {
        let (books, loads, is_denied) = (self.clone(), self.loads.clone(), self.is_denied.clone());
        let node = NodeResolver::new(move |_, context| {
            let title = format!("version {}", loads.fetch_add(1, SeqCst));
            async move { Ok(object(context.full_schema(), "Book", json!({ "title": title }))) }
        });
        let other = self.clone();
        let module = module(SDL)
            .node("Book", node)
            .field(
                "Subscription.bookChanged",
                Resolver::new(move |call| {
                    let events = books.events();
                    async move { Ok(EventSource::value(events.map(move |_| Ok(call.node("Book", "1"))).boxed())) }
                }),
            )
            .field(
                "Subscription.count",
                Resolver::new(move |_| {
                    let events = other.events();
                    async move { Ok(EventSource::value(events.boxed())) }
                }),
            )
            .field("Subscription.broken", Resolver::new(|_| async { Err::<EngineValue, _>(failure("no broker")) }))
            .value("Subscription.plain", json!(1))
            .checker(
                "Subscription.count",
                Checker::new(move |_, _| if is_denied.load(SeqCst) { Err(failure("denied")) } else { Ok(()) }),
            );
        change(module).engine()
    }
    fn events(&self) -> mpsc::UnboundedReceiver<Outcome<EngineValue>> {
        let (sender, events) = mpsc::unbounded();
        self.started.lock().unwrap().push(sender);
        events
    }
    fn send(&self, event: Outcome<Value>) {
        self.started.lock().unwrap().last().unwrap().unbounded_send(event.map(Into::into)).unwrap();
    }
    fn has_listener(&self) -> bool {
        !self.started.lock().unwrap().last().unwrap().is_closed()
    }
}

async fn start(runner: &Runner, query: &str) -> SubscriptionResults {
    match runner.run_incrementally(query, json!({})).await {
        EngineExecutionResult::Subscription(results) => results,
        other => panic!("did not start: {other:?}"),
    }
}
async fn next(results: &mut SubscriptionResults) -> Option<ExecutionResult> {
    let result = tokio::time::timeout(Duration::from_secs(10), results.next()).await;
    result.expect("nothing comes").transpose().unwrap()
}

#[tokio::test]
async fn each_event_sees_new_data() {
    let books = Books::default();
    let mut results = start(&books.runner(|it| it), "subscription { bookChanged(id: 1) { id title } }").await;
    assert_eq!(0, books.loads.load(SeqCst));
    for version in 0..3 {
        books.send(Ok(json!("changed")));
        let result = next(&mut results).await.unwrap();
        let expected = json!({"bookChanged": {"id": "1", "title": format!("version {version}")}});
        assert_eq!((expected, vec![]), (data(&result), errors(&result)));
    }
    assert!(books.has_listener());
    drop(results);
    assert!(!books.has_listener());
}

/// A module can make a reference once and send it again whenever something changed.
#[tokio::test]
async fn each_event_loads_a_shared_reference_again() {
    let node = |call: super::harness::Call| call.node("Book", "1");
    let root_field = |call: super::harness::Call| call.root_field("Book", "current", json!({}));
    let references: [fn(super::harness::Call) -> EngineValue; 2] = [node, root_field];
    for reference in references {
        let (books, loads) = (Books::default(), Arc::new(AtomicUsize::new(0)));
        let sender = books.clone();
        let changed = Resolver::new(move |call| {
            let (events, book) = (sender.events(), reference(call));
            async move { Ok(EventSource::value(events.map(move |_| Ok(book.clone())).boxed())) }
        });
        let current = Resolver::new(move |call| {
            let title = format!("version {}", loads.fetch_add(1, SeqCst));
            async move { Ok(call.new_object("Book", json!({ "id": "1", "title": title }))) }
        });
        // The field with the check starts before the book is loaded.
        let runner = books.runner(|module| {
            let module = module.field("Subscription.shared", changed).field("Query.current", current);
            module.checker("Book.title", Checker::allowing())
        });
        let mut results = start(&runner, "subscription { shared { id title } }").await;
        for version in 0..3 {
            books.send(Ok(json!("changed")));
            let result = next(&mut results).await.unwrap();
            let expected = json!({"shared": {"id": "1", "title": format!("version {version}")}});
            assert_eq!((expected, vec![]), (data(&result), errors(&result)));
        }
    }
}

#[tokio::test]
async fn ends_with_its_events() {
    let books = Books::default();
    let mut results = start(&books.runner(|it| it), "subscription { n: count }").await;
    books.send(Ok(json!(1)));
    books.send(Ok(json!(null)));
    books.send(Ok(json!(2)));
    books.started.lock().unwrap().clear();
    assert_eq!(json!({"n": 1}), data(&next(&mut results).await.unwrap()));
    // An event that breaks the promise of the schema does not end it.
    let result = next(&mut results).await.unwrap();
    assert_eq!((Value::Null, vec!["/n".to_owned()]), (data(&result), error_paths(&result)));
    assert_eq!(json!({"n": 2}), data(&next(&mut results).await.unwrap()));
    assert_eq!(None, next(&mut results).await);
}

#[tokio::test]
async fn does_not_start_after_a_mistake() {
    let books = Books::default();
    let runner = books.runner(|it| it);
    for (query, message) in [
        ("subscription { bookChanged(id: null) { id } }", "id"),
        ("subscription { count(from: 1) bookChanged(id: 1) { id } }", "one"),
        ("subscription($from: Int!) { count(from: $from) }", "from"),
        ("subscription { broken }", "/broken: no broker"),
        ("subscription { plain }", "has to return its events"),
        ("subscription { missing }", "Subscription.missing has no resolver"),
    ] {
        let result = runner.run_incrementally(query, json!({})).await;
        let EngineExecutionResult::Complete(result) = result else { panic!("{query} started") };
        let errors = errors(&result);
        assert!(errors[0].contains(message), "{query}: {errors:?}");
    }
    // Nothing is left to wait for, so the request is refused, and there is no data.
    for query in [
        "subscription S($no: Boolean = false) { count @include(if: $no) }",
        "subscription S($no: Boolean = false) { ... @include(if: $no) { count } }",
        "subscription S { count @skip(if: true) }",
    ] {
        let result = runner.run_incrementally(query, json!({})).await;
        assert_eq!([": Subscription operation 'S' must have exactly one root field"], errors(result.result())[..]);
        assert!(!result.result().is_data_present && result.result().errors[0].locations.is_some(), "{query}");
    }
    // The resolver is not called if the client may not see the field, nor if there is no place for the events.
    let result =
        runner.engine.execute(ExecutionInput::new("subscription { count }", SchemaId::Base), false).await.unwrap();
    assert!(errors(result.result())[0].contains("only one result"), "{result:?}");
    books.is_denied.store(true, SeqCst);
    let result = runner.run_incrementally("subscription { count }", json!({})).await;
    assert!(matches!(result, EngineExecutionResult::Complete(_)));
    assert!(errors(result.result())[0].contains("denied"), "{result:?}");
    assert!(books.started.lock().unwrap().is_empty());
}

#[tokio::test]
async fn ends_when_the_client_may_not_see_the_field_any_more() {
    let books = Books::default();
    let mut results = start(&books.runner(|it| it), "subscription { count }").await;
    books.send(Ok(json!(1)));
    assert_eq!(json!({"count": 1}), data(&next(&mut results).await.unwrap()));
    books.is_denied.store(true, SeqCst);
    books.send(Ok(json!(2)));
    let result = next(&mut results).await.unwrap();
    assert_eq!(Value::Null, data(&result));
    assert!(errors(&result)[0].contains("denied"), "{result:?}");
    assert!(!books.has_listener());
    assert_eq!(None, next(&mut results).await);
}

#[tokio::test]
async fn a_panic_while_polling_events_is_the_last_field_error() {
    let books = Books::default();
    let sender = books.clone();
    let changed = Resolver::new(move |_| {
        let events = sender.events().map(|_| -> Outcome<EngineValue> { panic!("event conversion failed") });
        async move { Ok(EventSource::value(events.boxed())) }
    });
    let runner = books.runner(|module| module.field("Subscription.shared", changed));
    let mut results = start(&runner, "subscription { book: shared { title } }").await;
    books.send(Ok(json!("changed")));
    let result = next(&mut results).await.unwrap();
    assert_eq!(json!({"book": null}), data(&result));
    assert_eq!(vec!["/book"], error_paths(&result));
    assert!(!books.has_listener());
    assert_eq!(None, next(&mut results).await);
}

#[tokio::test]
async fn a_failure_of_the_events_is_the_last_result() {
    let books = Books::default();
    let mut results = start(&books.runner(|it| it), "subscription { count }").await;
    books.send(Err(failure("connection lost")));
    books.send(Ok(json!(1)));
    let result = next(&mut results).await.unwrap();
    assert!(errors(&result)[0].starts_with("/count: ") && errors(&result)[0].ends_with("connection lost"));
    assert_eq!(None, next(&mut results).await);
}

/// Counts the requests, and how many of them have errors.
#[derive(Default)]
struct Counting {
    executed: AtomicUsize,
    failed: AtomicUsize,
}
impl Instrumentation for Counting {
    fn around_request<'a>(
        &'a self,
        input: ExecutionInput,
        execute: ExecuteRequest<'a>,
    ) -> Call<'a, EngineExecutionResult> {
        async move {
            self.executed.fetch_add(1, SeqCst);
            let result = execute(input).await?;
            self.failed.fetch_add(!result.result().errors.is_empty() as usize, SeqCst);
            Ok(result)
        }
        .boxed()
    }
}

#[tokio::test]
async fn the_start_and_each_event_are_measured() {
    let (books, counting) = (Books::default(), Arc::new(Counting::default()));
    let runner = books.runner(|module| module.config(|config| config.instrumentation = counting.clone()));
    let counts = || [&counting.executed, &counting.failed].map(|count| count.load(SeqCst));
    let mut results = start(&runner, "subscription { count }").await;
    assert_eq!([1, 0], counts());
    books.send(Ok(json!(1)));
    next(&mut results).await.unwrap();
    assert_eq!([2, 0], counts());
    books.send(Ok(json!(null)));
    next(&mut results).await.unwrap();
    assert_eq!([3, 1], counts());
}
