//! Fields with arguments below a selective resolver, in a running service.
//!
//! The tests of the engine can leave out `@resolver` on such a field, and then its object has one value for all
//! arguments. A service refuses that schema, so what a client gets can only be tested here.
use cortenql::prelude::*;
use schema::{item, query, Item, Priced};
use serde_json::json;

mod schema {
    cortenql::schema!("tests/schema/prices.graphqls");
}

/// The amount here is for no currency at all, and nobody may get it.
fn unpriced(ctx: &Context) -> Result<Item> {
    Item::builder(ctx).amount(-1).build()
}
#[resolver]
async fn item(ctx: FieldContext<query::Item>) -> FieldResult<query::Item> {
    unpriced(&ctx).map(Some)
}
#[resolver]
async fn priced(ctx: FieldContext<query::Priced>) -> FieldResult<query::Priced> {
    Ok(Some(Priced::from(unpriced(&ctx)?)))
}

#[resolver]
async fn amount(ctx: FieldContext<item::Amount>) -> FieldResult<item::Amount> {
    Ok(match ctx.arguments().currency()?.as_deref() {
        Some("EUR") => Some(80),
        Some("USD") => Some(100),
        _ => None,
    })
}
#[resolver(object = "amount(currency: $currency)", variables(currency = argument("currency")))]
async fn price(ctx: FieldContext<item::Price>) -> FieldResult<item::Price> {
    ctx.object_value().await?.amount()
}

#[tokio::test]
async fn each_place_gets_the_value_for_its_own_arguments() -> Result<()> {
    let service = compose([Module::new(schema::SDL, resolvers!("prices")?)])?.build().await?;
    for (query, expected) in [
        ("{ item { price } }", json!({ "item": { "price": 80 } })),
        // Another field with other arguments does not change the price, whichever comes first.
        ("{ item { price amount(currency: \"USD\") } }", json!({ "item": { "price": 80, "amount": 100 } })),
        ("{ item { amount(currency: \"USD\") price } }", json!({ "item": { "amount": 100, "price": 80 } })),
        ("{ item { price dollars: price(currency: \"USD\") } }", json!({ "item": { "price": 80, "dollars": 100 } })),
        // The interface does not know the argument, but the default of the type counts.
        ("{ priced { price } }", json!({ "priced": { "price": 80 } })),
        ("{ priced { ... on Item { price } } }", json!({ "priced": { "price": 80 } })),
    ] {
        let result = service.execute(ExecutionInput::new(query), &SchemaId::Base).await?;
        assert_eq!(json!({ "data": expected }), json!(result.to_specification()), "{query}");
    }
    Ok(())
}

/// Without a resolver, the object would have one amount for all currencies.
#[tokio::test]
async fn a_field_with_arguments_needs_a_resolver() {
    let sdl = schema::SDL.replace("\"USD\"): Int @resolver", "\"USD\"): Int");
    assert_ne!(schema::SDL, sdl);
    let service = compose([Module::new(sdl.leak(), resolvers!("prices").unwrap())]).unwrap().build().await;
    let error = service.err().expect("should not start").to_string();
    assert!(error.contains("Item.amount has arguments but is missing @resolver"), "{error}");
}
