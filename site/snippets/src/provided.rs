//! The page about field resolvers: services that a module makes itself.
use std::collections::HashMap;
use std::sync::Arc;

use cortenql::prelude::*;

mod generated {
    cortenql::schema!("schemas/fields.graphqls");
}
use generated::query;

struct Prices(HashMap<String, i32>);

// ANCHOR: provide
/// What is taken off a price, by ISBN.
#[provide]
#[derive(Default)]
struct Discounts(HashMap<String, i32>);

#[provide]
fn prices(discounts: Arc<Discounts>) -> Prices {
    let discount = |isbn: &str| discounts.0.get(isbn).copied().unwrap_or(0);
    let price = |isbn: &str, price| (isbn.to_owned(), price - discount(isbn));
    Prices(HashMap::from([price("111", 2400), price("222", 1150)]))
}
// ANCHOR_END: provide

#[resolver]
async fn price(ctx: FieldContext<query::Price>, prices: &Prices) -> FieldResult<query::Price> {
    let copies = ctx.arguments().copies()?;
    let Some(price) = prices.0.get(&ctx.arguments().isbn()?) else { return Ok(None) };
    price.checked_mul(copies).map(Some).ok_or_else(|| Throwable::message("That is too many copies"))
}

/// The service of `fields.rs`, but nobody has to give it the prices.
pub async fn service() -> Result<CortenQL> {
    compose([Module::new(generated::SDL, resolvers!("prices")?)])?.build().await
}
