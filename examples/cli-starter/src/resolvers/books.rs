//! Resolvers that share a database. `#[resolver(database)]` fills in the field of that name.
use std::sync::Arc;

use vd_tenant_api::global_id::GlobalID;
use vd_tenant_api::input::NoArguments;
use vd_tenant_api::resolver::{FieldResolver, NodeResolver, Requirements};
use vd_tenant_api::resolver_context::{FieldContext, NodeContext};
use vd_tenant_api::{Result, Throwable};
use vd_tenant_runtime::resolver;

use crate::database::Database;
use crate::schema::{book, mutation, query, Book};

/// Loads a book by its ID, for every resolver that refers to one.
struct BookNode {
    database: Arc<Database>,
}
#[resolver(database)]
impl NodeResolver<Book> for BookNode {
    async fn resolve(&self, ctx: NodeContext<Book>) -> Result<Book> {
        let book = self.database.get(ctx.id().internal_id()).ok_or_else(|| Throwable::message("Book not found"))?;
        Book::builder(&ctx).id(ctx.id().clone()).title(book.title).author(book.author).year(book.year).build()
    }
}

struct Books {
    database: Arc<Database>,
}
#[resolver(database)]
impl FieldResolver<query::Books> for Books {
    async fn resolve(&self, ctx: FieldContext<query::Books>) -> Result<Vec<Book>> {
        self.database.ids().into_iter().map(|id| ctx.node_ref(&GlobalID::new(id))).collect()
    }
}

struct BookById;
#[resolver]
impl FieldResolver<query::Book> for BookById {
    async fn resolve(&self, ctx: FieldContext<query::Book>) -> Result<Option<Book>> {
        ctx.node_ref(&ctx.arguments().id()?).map(Some)
    }
}

/// Computed from other fields of the book, also if the client does not select them.
struct Summary;
#[resolver]
impl FieldResolver<book::Summary> for Summary {
    fn requires(&self) -> Requirements<NoArguments> {
        Requirements::object("title author year")
    }
    async fn resolve(&self, ctx: FieldContext<book::Summary>) -> Result<String> {
        let book = ctx.object_value().await?;
        Ok(format!("{} by {} ({})", book.title_or_throw()?, book.author_or_throw()?, book.year_or_throw()?))
    }
}

struct AddBook {
    database: Arc<Database>,
}
#[resolver(database)]
impl FieldResolver<mutation::AddBook> for AddBook {
    async fn resolve(&self, ctx: FieldContext<mutation::AddBook>) -> Result<Book> {
        let arguments = ctx.arguments();
        let id = self.database.add(&arguments.title()?, &arguments.author()?, arguments.year()?);
        ctx.node_ref(&GlobalID::new(id))
    }
}

struct RemoveBook {
    database: Arc<Database>,
}
#[resolver(database)]
impl FieldResolver<mutation::RemoveBook> for RemoveBook {
    async fn resolve(&self, ctx: FieldContext<mutation::RemoveBook>) -> Result<bool> {
        Ok(self.database.remove(ctx.arguments().id()?.internal_id()))
    }
}
