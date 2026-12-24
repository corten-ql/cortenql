//! Subscriptions as functions with `#[resolver]`, in a running service.
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering::SeqCst};
use std::sync::Arc;

use cortenql::prelude::*;
use futures_util::stream::{self, BoxStream, StreamExt};
use schema::{book, query, subscription, Book, Reading};
use serde_json::{json, Value};
use tokio::sync::broadcast;

mod schema {
    cortenql::schema!("tests/schema/subscriptions.graphqls");
}

/// Tells everybody who listens that a book changed.
struct BookNews(broadcast::Sender<String>);
impl BookNews {
    fn publish(&self, id: &str) {
        self.0.send(id.to_owned()).unwrap();
    }
    fn changes(&self, id: String) -> BoxStream<'static, String> {
        let changed = stream::unfold(self.0.subscribe(), |mut news| async { Some((news.recv().await.ok()?, news)) });
        changed.filter(move |book| std::future::ready(*book == id)).boxed()
    }
}
/// How often a book was loaded, which is also its version.
#[derive(Default)]
struct Loads(AtomicUsize);

#[resolver]
async fn book_changed(
    ctx: SubscriptionContext<subscription::BookChanged>,
    news: &BookNews,
) -> SubscriptionResult<subscription::BookChanged> {
    let changes = news.changes(ctx.arguments().id()?);
    Ok(changes.map(move |id| ctx.node_ref(&GlobalID::new(id))).boxed())
}

#[resolver]
async fn book_read(ctx: SubscriptionContext<subscription::BookRead>) -> SubscriptionResult<subscription::BookRead> {
    let read = move |reader: Option<&str>| {
        let Some(reader) = reader else { return Ok(None) };
        let book = ctx.root_field_ref(query::Book, schema::QueryBookArguments::builder(&ctx).id("7").build()?)?;
        Reading::builder(&ctx).reader(reader.to_owned()).book(book).build().map(Some)
    };
    Ok(stream::iter([Some("Ada"), None]).map(read).boxed())
}

async fn measure(ctx: &ResolverContext) -> Result<i32> {
    let result: schema::Query = ctx.query("{ book(id: \"1\") { titleLength } }", Variables::new()).await?;
    result.book_or_throw()?.unwrap().title_length_or_throw()
}
#[resolver]
async fn measured(ctx: SubscriptionContext<subscription::Measured>) -> SubscriptionResult<subscription::Measured> {
    let first = measure(&ctx).await;
    Ok(stream::once(async { first }).chain(stream::once(async move { measure(&ctx).await })).boxed())
}

#[resolver]
async fn countdown(ctx: SubscriptionContext<subscription::Countdown>) -> SubscriptionResult<subscription::Countdown> {
    let from = ctx.arguments().from()?;
    if from > 10 {
        return Err(Throwable::message("too far away"));
    }
    let count = move |count: i32| match (from, count) {
        (3, 0) => Err(Throwable::message("it fell over")),
        (_, 0) => panic!("it exploded"),
        _ => Ok(count),
    };
    Ok(stream::iter((0..=from).rev()).map(count).boxed())
}

#[resolver]
async fn book(ctx: FieldContext<query::Book>) -> FieldResult<query::Book> {
    ctx.node_ref(&GlobalID::new(ctx.arguments().id()?)).map(Some)
}
#[resolver]
async fn book_node(ctx: NodeContext<Book>, loads: &Loads) -> NodeResult<Book> {
    let version = loads.0.fetch_add(1, SeqCst);
    Book::builder(&ctx).id(ctx.id().clone()).title(format!("version {version}")).build()
}
#[resolver(object = "title")]
async fn title_length(ctx: FieldContext<book::TitleLength>) -> FieldResult<book::TitleLength> {
    Ok(ctx.object_value().await?.title_or_throw()?.len() as i32)
}

struct App {
    cortenql: CortenQL,
    news: Arc<BookNews>,
    loads: Arc<Loads>,
    may_count: Arc<AtomicBool>,
}
impl App {
    async fn new() -> Self {
        let (news, loads) = (Arc::new(BookNews(broadcast::channel(16).0)), Arc::<Loads>::default());
        let may_count = Arc::new(AtomicBool::new(true));
        let may = may_count.clone();
        let checks = AccessChecks::new().field(subscription::Countdown, move |_: &Context| {
            may.load(SeqCst).then_some(()).ok_or_else(|| Throwable::message("not for you"))
        });
        let services = Services::default().with(news.clone()).with(loads.clone());
        let tenant = Tenant::new(schema::SDL, tenant_module!("subscriptions", services).unwrap());
        let builder = compose([tenant]).unwrap().with_checker_executor_factory(Arc::new(checks));
        Self { cortenql: builder.build().await.unwrap(), news, loads, may_count }
    }
    /// The responses that a client gets.
    fn subscribe<'a>(&'a self, query: &str) -> BoxStream<'a, Value> {
        let results = self.cortenql.reactive_execute(ExecutionInput::new(query), &SchemaId::Base);
        results.map(|result| result.unwrap().to_specification().into()).boxed()
    }
    async fn all(&self, query: &str) -> Vec<Value> {
        self.subscribe(query).collect().await
    }
}
#[track_caller]
fn assert_error(response: &Value, message: &str) {
    let error = &response["errors"][0];
    assert!(error["message"].as_str().is_some_and(|text| text.contains(message)), "{response}");
}

#[tokio::test]
async fn each_event_loads_the_book_again() {
    let app = App::new().await;
    let mut responses = app.subscribe("subscription { bookChanged(id: \"1\") { title titleLength } }");
    // The subscription starts when somebody waits for its first result.
    let publish = async {
        while app.news.0.receiver_count() == 0 {
            tokio::task::yield_now().await;
        }
        ["1", "2", "1"].iter().for_each(|id| app.news.publish(id));
    };
    let (first, ()) = tokio::join!(responses.next(), publish);
    let changed = |title: &str| json!({"data": {"bookChanged": {"title": title, "titleLength": 9}}});
    assert_eq!(Some(changed("version 0")), first);
    assert_eq!(Some(changed("version 1")), responses.next().await);
    assert_eq!(2, app.loads.0.load(SeqCst));
    drop(responses);
    assert_eq!(0, app.news.0.receiver_count());
}

#[tokio::test]
async fn events_can_be_objects_and_null() {
    let app = App::new().await;
    let responses = app.all("subscription { bookRead { reader book { title } } }").await;
    let read = json!({"reader": "Ada", "book": {"title": "version 0"}});
    assert_eq!(vec![json!({"data": {"bookRead": read}}), json!({"data": {"bookRead": null}})], responses);
}

#[tokio::test]
async fn queries_are_over_when_the_stream_runs() {
    let app = App::new().await;
    let responses = app.all("subscription { measured }").await;
    assert_eq!(json!({"data": {"measured": 9}}), responses[0]);
    assert_error(&responses[1], "ctx.query only works before the resolver of a subscription returns its stream");
}

#[tokio::test]
async fn a_failure_or_a_panic_ends_the_stream() {
    let app = App::new().await;
    for (from, message) in [(3, "it fell over"), (2, "it exploded")] {
        let responses = app.all(&format!("subscription {{ countdown(from: {from}) }}")).await;
        let (last, events) = responses.split_last().unwrap();
        let expected: Vec<_> = (1..=from).rev().map(|count| json!({"data": {"countdown": count}})).collect();
        assert_eq!(expected, events);
        assert_error(last, message);
        assert_eq!((&json!(["countdown"]), &json!(null)), (&last["errors"][0]["path"], &last["data"]));
    }
}

#[tokio::test]
async fn a_refused_subscription_gives_one_error() {
    let app = App::new().await;
    let [refused] = &app.all("subscription { countdown(from: 11) }").await[..] else { panic!() };
    assert_error(refused, "too far away");

    let mut responses = app.subscribe("subscription { countdown(from: 5) }");
    assert_eq!(Some(json!({"data": {"countdown": 5}})), responses.next().await);
    app.may_count.store(false, SeqCst);
    assert_error(&responses.next().await.unwrap(), "not for you");
    assert_eq!(None, responses.next().await);
    let [refused] = &app.all("subscription { countdown(from: 5) }").await[..] else { panic!() };
    assert_error(refused, "not for you");
}
