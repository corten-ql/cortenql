//! The page about required selections.
use cortenql::prelude::*;

mod generated {
    cortenql::schema!("schemas/requirements.graphqls");
}
use generated::{author, book, query, Author, Book, BookLabelArguments};

struct BookOfTheWeek;

#[resolver]
impl FieldResolver<query::BookOfTheWeek> for BookOfTheWeek {
    async fn resolve(&self, ctx: FieldContext<query::BookOfTheWeek>) -> Result<Book> {
        let author = Author::builder(&ctx).name("Mara Lind").build()?;
        Book::builder(&ctx).title("Tides").author(author).build()
    }
}

struct Country;

#[resolver]
impl FieldResolver<author::Country> for Country {
    async fn resolve(&self, _: FieldContext<author::Country>) -> Result<String> {
        Ok("Norway".into())
    }
}

// ANCHOR: resolver
struct Label;

#[resolver]
impl FieldResolver<book::Label> for Label {
    fn requires(&self) -> Requirements<BookLabelArguments> {
        Requirements::object("title author { name country @include(if: $withCountry) }")
            .with_variable(Variable::from_argument("withCountry", "withCountry"))
    }

    async fn resolve(&self, ctx: FieldContext<book::Label>) -> Result<String> {
        let book = ctx.object_value().await?;
        let author = book.author_or_throw()?;
        let label = format!("{} by {}", book.title_or_throw()?, author.name_or_throw()?);
        if ctx.arguments().with_country()? {
            return Ok(format!("{label} ({})", author.country_or_throw()?));
        }
        Ok(label)
    }
}
// ANCHOR_END: resolver

/// The service of this page.
pub async fn service() -> Result<CortenQL> {
    compose([Tenant::new(generated::SDL, tenant_module!("books")?)])?.build().await
}
