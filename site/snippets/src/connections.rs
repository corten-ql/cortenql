//! The page about connections.
use cortenql::prelude::*;

mod generated {
    cortenql::schema!("schemas/connections.graphqls");
}
use generated::{query, Book, BooksConnection};

// ANCHOR: resolver
const TITLES: [&str; 4] = ["Harbour", "Salt", "The Left Door", "Tides"];

struct Books;

#[resolver]
impl FieldResolver<query::Books> for Books {
    async fn resolve(&self, ctx: FieldContext<query::Books>) -> Result<BooksConnection> {
        BooksConnection::builder(&ctx)
            .total_count(TITLES.len() as i32)
            .from_list(ctx.arguments(), TITLES.to_vec(), DEFAULT_PAGE_SIZE, |title| {
                Book::builder(&ctx).title(title).build().map(Some)
            })
            .build()
    }
}
// ANCHOR_END: resolver

/// The service of this page.
pub async fn service() -> Result<CortenQL> {
    compose([Tenant::new(generated::SDL, tenant_module!("books")?)])?.build().await
}
