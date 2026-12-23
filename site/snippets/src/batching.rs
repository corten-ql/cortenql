//! The page about batching.
use std::sync::{Arc, Mutex};

use cortenql::prelude::*;

mod generated {
    cortenql::schema!("schemas/batching.graphqls");
}
use generated::{book, query, Book};

/// Stands for a database, and keeps the calls that it got.
#[derive(Default)]
pub struct Database {
    /// The calls, in their order.
    pub calls: Mutex<Vec<String>>,
}
impl Database {
    fn titles(&self, isbns: &[&str]) -> Vec<Option<&'static str>> {
        self.calls.lock().unwrap().push(format!("titles of {}", isbns.join(", ")));
        let title = |isbn: &&str| match *isbn {
            "111" => Some("The Left Door"),
            "222" => Some("Tides"),
            _ => None,
        };
        isbns.iter().map(title).collect()
    }
    fn stock(&self, isbns: &[String]) -> Vec<i32> {
        self.calls.lock().unwrap().push(format!("stock of {}", isbns.join(", ")));
        isbns.iter().map(|isbn| if isbn == "111" { 3 } else { 12 }).collect()
    }
}

#[resolver]
async fn books_by_isbn(ctx: FieldContext<query::BooksByIsbn>) -> FieldResult<query::BooksByIsbn> {
    ctx.arguments().isbns()?.into_iter().map(|isbn| ctx.node_ref(&GlobalID::new(isbn))).collect()
}

// ANCHOR: node
#[resolver]
async fn book_node(contexts: BatchNodeContext<Book>, database: &Database) -> BatchNodeResult<Book> {
    let isbns: Vec<_> = contexts.iter().map(|ctx| ctx.id().internal_id()).collect();
    let titles = database.titles(&isbns);
    // One result for each context, so one missing book does not fail the others.
    contexts.resolve_with(titles, |ctx, title| {
        let title = title.ok_or_else(|| Throwable::message("No such book"))?;
        Book::builder(ctx).id(ctx.id().clone()).title(title).build()
    })
}
// ANCHOR_END: node

// ANCHOR: field
#[resolver(object = "id")]
async fn copies_in_stock(
    contexts: BatchFieldContext<book::CopiesInStock>,
    database: &Database,
) -> BatchFieldResult<book::CopiesInStock> {
    let mut isbns = vec![];
    for book in contexts.object_values().await? {
        isbns.push(book.id_or_throw()?.internal_id().to_owned());
    }
    // The numbers have the order of the contexts.
    contexts.resolve_with(database.stock(&isbns), |_, copies| Ok(copies))
}
// ANCHOR_END: field

/// The service of this page on this database.
pub async fn service(database: Arc<Database>) -> Result<CortenQL> {
    let module = tenant_module!("books", Services::default().with(database))?;
    compose([Tenant::new(generated::SDL, module)])?.build().await
}
