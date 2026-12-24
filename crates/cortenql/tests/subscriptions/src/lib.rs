//! A module with subscriptions, as an app would have it. The tests run it in a service.
use std::sync::atomic::{AtomicUsize, Ordering::SeqCst};

use cortenql::prelude::*;
use futures_util::stream::{self, BoxStream, StreamExt};
use schema::{book, query, subscription, Book, Reading};
use tokio::sync::broadcast;

#[cfg(test)]
mod tests;

cortenql::module!();

/// Tells everybody who listens that a book changed.
pub struct BookNews(pub broadcast::Sender<String>);
impl BookNews {
    fn changes(&self, id: String) -> BoxStream<'static, String> {
        let changed = stream::unfold(self.0.subscribe(), |mut news| async { Some((news.recv().await.ok()?, news)) });
        changed.filter(move |book| std::future::ready(*book == id)).boxed()
    }
}
/// How often a book was loaded, which is also its version.
#[derive(Default)]
pub struct Loads(AtomicUsize);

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
