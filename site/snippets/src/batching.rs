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

struct BooksByIsbn;

#[resolver]
impl FieldResolver<query::BooksByIsbn> for BooksByIsbn {
    async fn resolve(&self, ctx: FieldContext<query::BooksByIsbn>) -> Result<Vec<Book>> {
        ctx.arguments().isbns()?.into_iter().map(|isbn| ctx.node_ref(&GlobalID::new(isbn))).collect()
    }
}

// ANCHOR: node
struct BookNode {
    database: Arc<Database>,
}

#[resolver(database)]
impl BatchNodeResolver<Book> for BookNode {
    async fn batch_resolve(&self, contexts: Vec<NodeContext<Book>>) -> Result<NodeResults<Book>> {
        let isbns: Vec<_> = contexts.iter().map(|ctx| ctx.id().internal_id()).collect();
        let titles = self.database.titles(&isbns);
        let book = |ctx: &NodeContext<Book>, title: Option<&str>| {
            let title = title.ok_or_else(|| Throwable::message("No such book"))?;
            Book::builder(ctx).id(ctx.id().clone()).title(title).build()
        };
        // One result for each context, so one missing book does not fail the others.
        Ok(contexts.iter().zip(titles).map(|(ctx, title)| (ctx.clone(), book(ctx, title))).collect())
    }
}
// ANCHOR_END: node

// ANCHOR: field
struct CopiesInStock {
    database: Arc<Database>,
}

#[resolver(database)]
impl BatchFieldResolver<book::CopiesInStock> for CopiesInStock {
    fn requires(&self) -> Requirements<NoArguments> {
        Requirements::object("id")
    }

    async fn batch_resolve(&self, contexts: Vec<FieldContext<book::CopiesInStock>>) -> Result<Vec<Result<i32>>> {
        let mut isbns = vec![];
        for ctx in &contexts {
            isbns.push(ctx.object_value().await?.id_or_throw()?.internal_id().to_owned());
        }
        // The results have the order of the contexts.
        Ok(self.database.stock(&isbns).into_iter().map(Ok).collect())
    }
}
// ANCHOR_END: field

/// The service of this page on this database.
pub async fn service(database: Arc<Database>) -> Result<CortenQL> {
    let module = tenant_module!("books", Services::default().with(database))?;
    compose([Tenant::new(generated::SDL, module)])?.build().await
}
