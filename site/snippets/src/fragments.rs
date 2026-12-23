//! The page about required selections: fragments that resolvers share.
use cortenql::prelude::*;

mod generated {
    cortenql::schema!("schemas/fragments.graphqls");
}
use generated::{book, query, Author, Book};

#[resolver]
async fn book_of_the_week(ctx: FieldContext<query::BookOfTheWeek>) -> FieldResult<query::BookOfTheWeek> {
    let author = Author::builder(&ctx).name("Mara Lind").build()?;
    Book::builder(&ctx).title("Tides").author(author).build()
}

// ANCHOR: fragment
#[fragment]
const BOOK_CREDITS: &str = "fragment BookCredits on Book { title author { name } }";

#[resolver(object = "...BookCredits")]
async fn label(ctx: FieldContext<book::Label>) -> FieldResult<book::Label> {
    let book = ctx.object_value().await?;
    Ok(format!("{} by {}", book.title_or_throw()?, book.author_or_throw()?.name_or_throw()?))
}

#[resolver(object = "...BookCredits")]
async fn shelf_mark(ctx: FieldContext<book::ShelfMark>) -> FieldResult<book::ShelfMark> {
    let book = ctx.object_value().await?;
    Ok(format!("{:.3}-{:.1}", book.author_or_throw()?.name_or_throw()?, book.title_or_throw()?))
}
// ANCHOR_END: fragment

/// The service of this part of the page.
pub async fn service() -> Result<CortenQL> {
    compose([Tenant::new(generated::SDL, tenant_module!("books")?)])?.build().await
}
