//! The page about field resolvers: arguments and services.
use std::collections::HashMap;
use std::sync::Arc;

use cortenql::prelude::*;

mod generated {
    cortenql::schema!("schemas/fields.graphqls");
}
use generated::query;

// ANCHOR: resolver
/// Prices in cents by ISBN. Stands for a database.
struct Prices(HashMap<String, i32>);

#[resolver]
async fn price(ctx: FieldContext<query::Price>, prices: &Prices) -> FieldResult<query::Price> {
    let isbn = ctx.arguments().isbn()?;
    let copies = ctx.arguments().copies()?;
    Ok(prices.0.get(&isbn).map(|price| price * copies))
}
// ANCHOR_END: resolver

// ANCHOR: module
fn tenant(prices: Prices) -> Result<Tenant> {
    let services = Services::default().with(Arc::new(prices));
    Ok(Tenant::new(generated::SDL, tenant_module!("prices", services)?))
}
// ANCHOR_END: module

/// The service of this page.
pub async fn service() -> Result<CortenQL> {
    let prices = Prices(HashMap::from([("111".to_owned(), 2400), ("222".to_owned(), 1150)]));
    compose([tenant(prices)?])?.build().await
}
