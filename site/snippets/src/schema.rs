//! The page about the schema: what `schema!` generates.
use cortenql::prelude::*;

// ANCHOR: generate
mod generated {
    cortenql::schema!("schemas/schema.graphqls");
}
use generated::{query, Book, Format};
// ANCHOR_END: generate

// ANCHOR: resolver
struct Books;

#[resolver]
impl FieldResolver<query::Books> for Books {
    async fn resolve(&self, ctx: FieldContext<query::Books>) -> Result<Vec<Book>> {
        // Nothing in the filter is required, so there are two levels of `Option`.
        let filter = ctx.arguments().filter()?;
        let format = filter.map(|filter| filter.format()).transpose()?.flatten();

        let mut books = vec![];
        if format != Some(Format::Paperback) {
            let book = Book::builder(&ctx).isbn("111").title("The Left Door");
            books.push(book.format(Format::Hardcover).build()?);
        }
        if format != Some(Format::Hardcover) {
            let book = Book::builder(&ctx).isbn("222").title("Tides").subtitle("A Field Guide".to_owned());
            books.push(book.format(Format::Paperback).build()?);
        }
        Ok(books)
    }
}
// ANCHOR_END: resolver

/// The service of this page.
pub async fn service() -> Result<CortenQL> {
    compose([Tenant::new(generated::SDL, tenant_module!("books")?)])?.build().await
}
