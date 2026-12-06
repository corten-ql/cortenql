//! Kotlin: `BatchFieldResolverContract`, `FieldDataLoaderContract`.
use std::sync::{Arc, Mutex};

use futures_util::future::join_all;
use serde_json::{json, Value};

use super::harness::*;

/// `Query.items` gives items whose `x` counts up from one.
fn items(y: Resolver) -> Runner {
    let items = Resolver::new(|call| async move {
        let items = (1..=call.args.int("size")?).map(|x| call.new_object("Item", json!({"x": x})));
        Ok(items.collect::<Vec<_>>())
    });
    module("extend type Query { items(size: Int = 2): [Item!]! } type Item { x: Int y: Int }")
        .field("Query.items", items)
        .field("Item.y", y)
        .engine()
}

#[tokio::test]
async fn items_of_a_batch_read_their_own_objects() {
    let y = Resolver::batch(|selectors, _| async move {
        let objects = join_all(selectors.iter().map(|selector| (selector.sync_object_value_getter)())).await;
        let values = objects.into_iter().map(|object| Ok(json!(object?.int("x")? + 1).into()));
        Ok(selectors.into_iter().zip(values).collect())
    });
    let runner = items(y.object(required("Item", "x")));
    runner.assert_data("{ items(size: 1) { x y } }", json!({"items": [{"x": 1, "y": 2}]})).await;
    runner.assert_data("{ items { x y } }", json!({"items": [{"x": 1, "y": 2}, {"x": 2, "y": 3}]})).await;
}

#[tokio::test]
async fn items_of_a_list_are_one_batch() {
    let y = Resolver::batch(|selectors, _| async move {
        let size = selectors.len();
        each(selectors, |_| Ok(json!(size).into()))
    });
    items(y).assert_data("{ items { x y } }", json!({"items": [{"x": 1, "y": 2}, {"x": 2, "y": 2}]})).await;
}

#[tokio::test]
async fn a_failing_batch_fails_all_its_items() {
    let runner = items(Resolver::batch(|_, _| async { Err(failure("Item y resolver failed")) }));
    let result = runner.run("{ items { x y } }").await;
    assert_eq!(json!({"items": [{"x": 1, "y": null}, {"x": 2, "y": null}]}), data(&result));
    assert_eq!(vec!["/items[0]/y", "/items[1]/y"], error_paths(&result));
    for error in &result.errors {
        assert!(error.message.contains("Item y resolver failed"));
        assert_eq!("DataFetchingException", error.error_type.as_str());
    }
}

#[tokio::test]
async fn an_item_of_a_batch_can_fail_alone() {
    let y = Resolver::batch(|selectors, _| async move {
        let mut results = Vec::new();
        for selector in selectors {
            let x = (selector.sync_object_value_getter)().await?.int("x")?;
            let even = || failure(format!("Even idx for item: {x}"));
            results.push((selector, if x % 2 == 0 { Err(even()) } else { Ok(json!(x).into()) }));
        }
        Ok(results.into_iter().collect())
    });
    let result = items(y.object(required("Item", "x"))).run("{ items { x y } }").await;
    assert_eq!(json!({"items": [{"x": 1, "y": 1}, {"x": 2, "y": null}]}), data(&result));
    assert_eq!(vec!["/items[1]/y"], error_paths(&result));
    assert!(result.errors[0].message.contains("Even idx for item"));
    assert_eq!("DataFetchingException", result.errors[0].error_type.as_str());
}

#[tokio::test]
async fn a_batch_does_not_have_the_fragments_and_variables_of_one_item() {
    let scopes = Arc::new(Mutex::new(Vec::new()));
    let seen = scopes.clone();
    let y = Resolver::batch(move |selectors, context| {
        let scope = context.field_scope();
        seen.lock().unwrap().push((scope.fragments.len(), scope.variables.len(), selectors.len()));
        async move { each(selectors, |_| Ok(Value::Null.into())) }
    });
    let query = "query($size: Int!) { items(size: $size) { ...Fields } } fragment Fields on Item { x y }";
    let result = items(y).run_with(query, json!({"size": 3})).await;
    assert_eq!(Vec::<String>::new(), errors(&result));
    assert_eq!(vec![(0, 0, 3)], *scopes.lock().unwrap());
}
