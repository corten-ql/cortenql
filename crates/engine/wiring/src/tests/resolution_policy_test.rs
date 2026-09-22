// Ported from ParentManagedValueContract.kt, StandardResolutionValueContract.kt, NamespaceTypeContract.kt,
// MutationFieldCheckerFailureContract.kt and ExecutionSelectionSetContract.kt
use std::sync::{Arc, Mutex};

use serde_json::{json, Value};
use vd_engine_api::engine_value::{EngineValue, ParentManagedValue, StandardResolutionValue};

use super::harness::*;

const LEVELS: &str = "extend type Query { foo: Foo nested: Level1 list: [Foo] }
    type Foo { bar: String }
    type Level1 { level2: Level2 value: String }
    type Level2 { level3: Level3 value: String }
    type Level3 { value: String }";

fn managed(value: EngineValue) -> Outcome<EngineValue> {
    Ok(EngineValue::ParentManaged(ParentManagedValue::new(value)?))
}
fn skipped() -> Resolver {
    Resolver::new(|_| async { Err::<Value, _>(failure("should be skipped")) })
}

#[tokio::test]
async fn a_parent_can_manage_the_fields_below() {
    let foo = Resolver::new(|call| async move { managed(call.new_object("Foo", json!({"bar": "parent"}))) });
    let nested = Resolver::new(|call| async move {
        let levels = json!({"value": "l1", "level2": {"value": "l2", "level3": {"value": "l3"}}});
        managed(call.new_object("Level1", levels))
    });
    let list = Resolver::new(|call| async move {
        managed(["one", "two"].map(|bar| call.new_object("Foo", json!({ "bar": bar }))).to_vec().into())
    });
    let runner = module(LEVELS)
        .field("Query.foo", foo)
        .field("Query.nested", nested)
        .field("Query.list", list)
        .field("Foo.bar", skipped())
        .field("Level1.level2", skipped())
        .field("Level2.level3", skipped())
        .field("Level3.value", skipped())
        .engine();
    runner.assert_data("{ foo { bar } }", json!({"foo": {"bar": "parent"}})).await;
    let expected = json!({"nested": {"value": "l1", "level2": {"value": "l2", "level3": {"value": "l3"}}}});
    runner.assert_data("{ nested { value level2 { value level3 { value } } } }", expected).await;
    runner.assert_data("{ list { bar } }", json!({"list": [{"bar": "one"}, {"bar": "two"}]})).await;
}

#[tokio::test]
async fn standard_resolution_uses_the_resolvers_below() {
    let foo = Resolver::new(|call| async move {
        let value = call.new_object("Foo", json!({"bar": "parent"}));
        Ok(EngineValue::StandardResolution(StandardResolutionValue::new(value)?))
    });
    let runner = module(LEVELS).field("Query.foo", foo).value("Foo.bar", json!("resolver")).engine();
    runner.assert_data("{ foo { bar } }", json!({"foo": {"bar": "resolver"}})).await;
}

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
