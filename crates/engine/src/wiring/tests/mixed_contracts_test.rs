// Ported from NamespaceTypeContract.kt, MutationFieldCheckerFailureContract.kt and ExecutionSelectionSetContract.kt
use std::sync::{Arc, Mutex};

use serde_json::json;

use super::harness::*;

#[tokio::test]
async fn namespaces_need_no_resolvers() {
    let rooms = Resolver::new(|call| async move {
        Ok(vec![
            call.new_object("RoomType", json!({"id": "1", "description": "Entire place"})),
            call.new_object("RoomType", json!({"id": "2", "description": "Private room"})),
        ])
    });
    let runner = module(
        "type Listings @namespaceType { rooms: [RoomType] @resolver pricing: Pricing }
         type Pricing @namespaceType { currencies: [String] @resolver }
         type RoomType { id: ID! description: String }
         extend type Query { listings: Listings }",
    )
    .field("Listings.rooms", rooms)
    .value("Pricing.currencies", json!(["USD", "EUR"]))
    .engine();
    let query = "{ listings { rooms { id description } pricing { currencies } } }";
    let rooms = json!([{"id": "1", "description": "Entire place"}, {"id": "2", "description": "Private room"}]);
    let expected = json!({"listings": {"rooms": rooms, "pricing": {"currencies": ["USD", "EUR"]}}});
    runner.assert_data(query, expected).await;
}

#[tokio::test]
async fn a_mutation_that_gives_a_list_can_be_denied() {
    let runner = module("extend type Mutation { getUrls: [String!] }")
        .value("Mutation.getUrls", json!(["url1", "url2"]))
        .checker("Mutation.getUrls", Checker::denying("not authorized"))
        .engine();
    let result = runner.run("mutation { getUrls }").await;
    assert_eq!(json!({"getUrls": null}), data(&result));
    let [error] = &errors(&result)[..] else { panic!("{:?}", result.errors) };
    assert!(error.starts_with("/getUrls: ") && error.contains("not authorized"), "{error}");
}

#[tokio::test]
async fn resolvers_can_see_selections_in_named_fragments() {
    let received = Arc::new(Mutex::new(None));
    let selections = received.clone();
    let item = Resolver::new(move |call| {
        *selections.lock().unwrap() = call.selections.clone();
        async move { Ok(call.new_object("Item", json!({"id": "item-1"}))) }
    });
    let runner = module("extend type Query { item: Item } type Item { id: ID! name: String }")
        .field("Query.item", item)
        .engine();
    let query = "{ item { ...ItemFields } } fragment ItemFields on Item { id }";
    runner.assert_data(query, json!({"item": {"id": "item-1"}})).await;
    let selections = received.lock().unwrap().take().unwrap();
    assert!(selections.contains_field("Item", "id").unwrap());
    assert!(!selections.contains_field("Item", "name").unwrap());
}
