//! The page about nodes and global IDs.
use cortenql::prelude::*;

mod generated {
    cortenql::schema!("schemas/nodes.graphqls");
}
use generated::{query, Book};

// ANCHOR: node
/// Loads a book, whoever refers to it.
#[resolver]
async fn book_node(ctx: NodeContext<Book>) -> NodeResult<Book> {
    let title = match ctx.id().internal_id() {
        "111" => "The Left Door",
        "222" => "Tides",
        isbn => return Err(Throwable::message(format!("No book has the ISBN {isbn}"))),
    };
    Book::builder(&ctx).id(ctx.id().clone()).title(title).build()
}
// ANCHOR_END: node

// ANCHOR: reference
/// Refers to a book by its ID, without loading it.
#[resolver]
async fn book_by_isbn(ctx: FieldContext<query::BookByIsbn>) -> FieldResult<query::BookByIsbn> {
    let id = GlobalID::new(ctx.arguments().isbn()?);
    ctx.node_ref(&id).map(Some)
}
// ANCHOR_END: reference

/// The service of this page.
pub async fn service() -> Result<CortenQL> {
    compose([Tenant::new(generated::SDL, tenant_module!("books")?)])?.build().await
}
