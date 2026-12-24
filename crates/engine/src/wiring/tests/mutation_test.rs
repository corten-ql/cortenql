//! What a mutation changed is seen by everything after it in the same request.
use std::sync::atomic::{AtomicI64, Ordering};
use std::sync::Arc;

use serde_json::json;

use super::harness::*;
use crate::api::engine_object_data::EngineObjectData;

const SDL: &str = "extend type Query { product: Product stock: Int shop: Shop }
    type Shop { stock: Int }
    extend type Mutation { sell(left: Int!): Product sellInShop(left: Int!): Shop admin: Admin }
    type Admin @namespaceType { sell(left: Int!): Product }
    type Product implements Node { id: ID! stock: Int stockOfQuery: Int }";

/// A shop that starts with a stock of 9. Everything reads the stock, and the mutations set it.
fn shop() -> Module {
    let stock = Arc::new(AtomicI64::new(9));
    let read = || {
        let stock = stock.clone();
        move || stock.load(Ordering::SeqCst)
    };
    let (node, query, in_shop, check) = (read(), read(), read(), read());
    let sell = || {
        let stock = stock.clone();
        Resolver::new(move |call| {
            let stock = stock.clone();
            async move {
                let query = "product { stock }";
                let before = child(&call.run_query(query, json!({})).await?, "product")?.int("stock")?;
                assert_eq!(stock.load(Ordering::SeqCst), before);
                let left = call.args.int("left")?;
                stock.store(left, Ordering::SeqCst);
                assert_eq!(left, child(&call.run_query(query, json!({})).await?, "product")?.int("stock")?);
                Ok(call.node("Product", "1"))
            }
        })
    };
    let write = stock.clone();
    let sell_in_shop = Resolver::new(move |call| {
        write.store(call.args.int("left").unwrap(), Ordering::SeqCst);
        std::future::ready(Ok(call.root_field("Shop", "shop", json!({}))))
    });
    // Fails if it does not get the stock as it is when the check runs.
    let checker = Checker::new(move |_, data| match data["key"].int("stock")? == check() {
        true => Ok(()),
        false => Err(failure("the check read an old stock")),
    });
    module(SDL)
        .field("Query.product", Resolver::new(|call| async move { Ok(call.node("Product", "1")) }))
        .field("Query.stock", Resolver::new(move |_| std::future::ready(Ok(json!(query())))))
        .field("Query.shop", Resolver::new(|call| async move { Ok(call.new_object("Shop", json!({}))) }))
        .field("Shop.stock", Resolver::new(move |_| std::future::ready(Ok(json!(in_shop())))))
        .field("Mutation.sellInShop", sell_in_shop)
        .checker("Mutation.sellInShop", Checker::allowing().requiring("key", required("Query", "shop { stock }")))
        .field("Mutation.sell", sell())
        .field("Admin.sell", sell())
        .checker("Mutation.sell", checker.requiring("key", required("Query", "stock")))
        .node(
            "Product",
            NodeResolver::batch(move |selectors, context| {
                let stock = node();
                async move {
                    each(selectors, |_| {
                        Ok(object(context.full_schema(), "Product", json!({ "stock": stock }))
                            as Arc<dyn EngineObjectData>)
                    })
                }
            }),
        )
        .field(
            "Product.stockOfQuery",
            Resolver::new(|call| async move { call.query.json("stock") }).query(required("Query", "stock")),
        )
}

#[tokio::test]
async fn each_mutation_sees_what_the_one_before_it_changed() {
    let after = |left: i64| json!({ "stock": left, "stockOfQuery": left });
    let fields = "{ stock stockOfQuery }";
    let query = format!("mutation {{ a: sell(left: 5) {fields} b: sell(left: 4) {fields} c: sell(left: 3) {fields} }}");
    shop().engine().assert_data(&query, json!({ "a": after(5), "b": after(4), "c": after(3) })).await;
    let query = format!("mutation {{ admin {{ a: sell(left: 5) {fields} b: sell(left: 4) {fields} }} }}");
    shop().engine().assert_data(&query, json!({ "admin": { "a": after(5), "b": after(4) } })).await;
    // The check of the mutation reads the same field that the mutation refers to.
    let query = "mutation { a: sellInShop(left: 5) { stock } b: sellInShop(left: 4) { stock } }";
    shop().engine().assert_data(query, json!({ "a": { "stock": 5 }, "b": { "stock": 4 } })).await;
}
