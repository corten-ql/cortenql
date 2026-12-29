//! A small app that uses the parts of CortenQL whose flow is recorded.
use std::sync::Arc;

use cortenql::prelude::*;
use futures_util::stream::{self, StreamExt};
use schema::{book, mutation, query, subscription, Author, Book, Query};

cortenql::module!();

/// Starts the app: puts its modules together, adds an access check, and builds the engine.
pub async fn start() -> Result<CortenQL> {
    let app = compose([module()])?;
    let checks = AccessChecks::new().field(book::Price, |_: &Context| Err(Error::message("Only for the staff")));
    app.with_checker_executor_factory(Arc::new(checks)).build().await
}

const BOOKS: [&str; 3] = ["Emma", "Dune", "Ulysses"];

/// The books of the library.
#[provide]
#[derive(Default)]
struct Shelf;
impl Shelf {
    fn price(&self, title: &str) -> i32 {
        title.len() as i32
    }
}

fn book(ctx: &ResolverContext, title: &str, shelf: &Shelf) -> Result<Book> {
    Book::builder(ctx).title(title.to_owned()).price(shelf.price(title)).build()
}

/// Gives objects.
#[resolver]
async fn books(ctx: FieldContext<query::Books>, shelf: &Shelf) -> FieldResult<query::Books> {
    let count = ctx.arguments().count()?.unwrap_or(1) as usize;
    let books = BOOKS.iter().take(count);
    books.map(|title| book(&ctx, title, shelf).map(Some)).collect::<Result<_>>().map(Some)
}

/// Gives the author of all books of the request at once, as a reference to a node.
#[resolver(object = "title")]
async fn author(contexts: BatchFieldContext<book::Author>) -> BatchFieldResult<book::Author> {
    contexts.resolve_with(contexts.object_values().await?, |ctx, book| {
        let title = book.try_title()?.unwrap_or_default();
        ctx.node_ref(&ctx.global_id_for(format!("of {title}"))).map(Some)
    })
}

/// Loads an author by ID.
#[resolver]
async fn author_node(ctx: NodeContext<Author>) -> NodeResult<Author> {
    let name = format!("Author {}", ctx.id().internal_id());
    Author::builder(&ctx).id(ctx.id().clone()).name(name).build()
}

/// Requires two other fields. One of them has a resolver too.
#[resolver(object = "title author { name }")]
async fn label(ctx: FieldContext<book::Label>) -> FieldResult<book::Label> {
    let book = ctx.object_value().await?;
    let author = book.try_author()?.map(|author| author.try_name()).transpose()?.flatten();
    Ok(Some(format!("{} by {}", book.try_title()?.unwrap_or_default(), author.unwrap_or_default())))
}

/// Runs a query of its own.
#[resolver]
async fn report(ctx: FieldContext<query::Report>) -> FieldResult<query::Report> {
    let result: Query = ctx.query("{ books(count: 1) { title } }", Variables::new()).await?;
    let count = result.try_books()?.map_or(0, |books| books.len());
    Ok(Some(format!("{}: {count} book", ctx.arguments().title()?)))
}

/// Changes something, or fails.
#[resolver]
async fn rename(ctx: FieldContext<mutation::Rename>, shelf: &Shelf) -> FieldResult<mutation::Rename> {
    let title = ctx.arguments().title()?;
    if title.is_empty() {
        return Err(Error::message("A book needs a title"));
    }
    book(&ctx, &title, shelf).map(Some)
}

/// Gives two events.
#[resolver]
async fn readings(
    ctx: SubscriptionContext<subscription::Readings>,
    shelf: &Shelf,
) -> SubscriptionResult<subscription::Readings> {
    let books: Vec<_> = BOOKS.iter().take(2).map(|title| book(&ctx, title, shelf).map(Some)).collect();
    Ok(stream::iter(books).boxed())
}
