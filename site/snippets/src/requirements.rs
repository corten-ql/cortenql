//! The page about required selections.
use cortenql::prelude::*;

mod generated {
    cortenql::schema!("schemas/requirements.graphqls");
}
use generated::{author, book, query, Author, Book};

#[resolver]
async fn book_of_the_week(ctx: FieldContext<query::BookOfTheWeek>) -> FieldResult<query::BookOfTheWeek> {
    let author = Author::builder(&ctx).name("Mara Lind").build()?;
    Book::builder(&ctx).title("Tides").author(author).build()
}

#[resolver]
async fn country(_: FieldContext<author::Country>) -> FieldResult<author::Country> {
    Ok("Norway".into())
}

// ANCHOR: resolver
#[resolver(
    object = "title author { name country @include(if: $withCountry) }",
    variables(withCountry = argument("withCountry")),
)]
async fn label(ctx: FieldContext<book::Label>) -> FieldResult<book::Label> {
    let book = ctx.object_value().await?;
    let author = book.try_author()?;
    let label = format!("{} by {}", book.try_title()?, author.try_name()?);
    if ctx.arguments().with_country()? {
        return Ok(format!("{label} ({})", author.try_country()?));
    }
    Ok(label)
}
// ANCHOR_END: resolver

/// The service of this page.
pub async fn service() -> Result<CortenQL> {
    compose([Module::new(generated::SDL, resolvers!("books")?)])?.build().await
}
