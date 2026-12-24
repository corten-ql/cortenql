// Ported from OperationValidationContract.kt, OperationDirectivesContract.kt and
// ConditionalDirectivesExecutionContract.kt. Scoped schemas are not ported yet. The rules for `@defer`
// have more tests in the engine runtime.
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

use serde_json::{json, Value};

use super::harness::*;
use crate::api::execution_result::ExecutionResult;

/// A resolver that counts how often it runs.
fn counting(calls: &Arc<AtomicUsize>, value: Value) -> Resolver {
    let calls = calls.clone();
    Resolver::new(move |_| {
        calls.fetch_add(1, Ordering::SeqCst);
        let value = value.clone();
        async { Ok(value) }
    })
}

/// The result has no data, and these parts in its errors.
#[track_caller]
fn assert_invalid(result: &ExecutionResult, messages: &[&str]) {
    assert_eq!(messages.len(), result.errors.len(), "{:?}", result.errors);
    for message in messages {
        assert!(result.errors.iter().any(|error| error.message.contains(message)), "{message}: {:?}", result.errors);
    }
    assert!(result.errors.iter().all(|error| error.error_type.as_str() == "ValidationError"));
    assert!(!result.is_data_present);
}

#[tokio::test]
async fn directives_on_operations() {
    let calls = Arc::new(AtomicUsize::new(0));
    let sdl = "directive @metadata(tag: String!) on QUERY | MUTATION | SUBSCRIPTION
        directive @fieldOnly on FIELD
        extend type Query { value: Int } extend type Mutation { value: Int } extend type Subscription { value: Int }";
    let runner = ["Query.value", "Mutation.value"]
        .into_iter()
        .fold(module(sdl), |module, coordinate| module.field(coordinate, counting(&calls, json!(9))))
        .field("Subscription.value", counting(&calls, json!(9)).as_event())
        .engine();
    for operation in ["query", "mutation", "subscription"] {
        let query = format!("{operation}($tag: String!) @metadata(tag: $tag) {{ value }}");
        let result = runner.run_with(&query, json!({"tag": "request"})).await;
        assert_eq!((json!({"value": 9}), vec![]), (data(&result), errors(&result)));
    }
    calls.store(0, Ordering::SeqCst);
    for (directive, message, name) in [
        ("@metadata", "Missing directive argument", "tag"),
        ("@unknown", "Unknown directive", "unknown"),
        ("@fieldOnly", "not allowed here", "fieldOnly"),
    ] {
        let result = runner.run(&format!("query {directive} {{ value }}")).await;
        assert_invalid(&result, &[message]);
        assert!(result.errors[0].message.contains(name));
    }
    assert_eq!(0, calls.load(Ordering::SeqCst));
}

#[tokio::test]
async fn directives_on_fragment_definitions() {
    let calls = Arc::new(AtomicUsize::new(0));
    let runner = module(
        "directive @metadata(id: String!) repeatable on FRAGMENT_DEFINITION
         directive @bypassPolicyCheck on FIELD
         extend type Query { source: Int }",
    )
    .field("Query.source", counting(&calls, json!(9)))
    .engine();
    runner.assert_data("{ source @bypassPolicyCheck }", json!({"source": 9})).await;
    let query = "{ ...Client }
        fragment Client on Query @metadata(id: \"first\") @metadata(id: \"second\") { ...Input }
        fragment Input on Query @metadata(id: \"input\") { result: source }";
    runner.assert_data(query, json!({"result": 9})).await;
    calls.store(0, Ordering::SeqCst);
    for directive in ["@include(if: true)", "@skip(if: false)"] {
        for (client, input) in [(directive, ""), ("", directive)] {
            let query = format!(
                "{{ ...Client }} fragment Client on Query {client} {{ ...Input }}
                 fragment Input on Query {input} {{ source }}"
            );
            assert_invalid(&runner.run(&query).await, &["not allowed here"]);
        }
    }
    assert_invalid(&runner.run("{ source other }").await, &["FieldUndefined@[other]"]);
    assert_eq!(0, calls.load(Ordering::SeqCst));
}

#[tokio::test]
async fn a_skipped_fragment_can_have_only_a_spread() {
    let calls = Arc::new(AtomicUsize::new(0));
    let runner = module("extend type Query { item: Item } type Item { id: ID! hidden: String }")
        .object("Query.item", json!({"id": "item-1"}))
        .field("Item.hidden", counting(&calls, json!("hidden")))
        .engine();
    let query = "{ item { id ... on Item @skip(if: true) { ...Hidden } } } fragment Hidden on Item { hidden }";
    runner.assert_data(query, json!({"item": {"id": "item-1"}})).await;
    assert_eq!(0, calls.load(Ordering::SeqCst));
}

const ITEMS: &str = "extend type Query { item: Item }
    extend type Mutation { item: Item admin: Admin }
    type Admin @namespaceType { item: Item }
    extend type Subscription {
        item: Item nullItem: Item requiredItem: Item! abstractItem: Valued unionItem: AnyItem
        items: [Valued] emptyItems: [Valued] nullItems: [Valued]
    }
    interface Valued { value: Int }
    type Item implements Valued { value: Int child: Item }
    type OtherItem implements Valued { value: Int }
    union AnyItem = Item | OtherItem";

fn items(calls: &Arc<AtomicUsize>) -> Runner {
    let item = |_: &str| {
        let calls = calls.clone();
        Resolver::new(move |call| {
            calls.fetch_add(1, Ordering::SeqCst);
            async move { Ok(call.new_object("Item", json!({}))) }
        })
    };
    let list = Resolver::new(|call| async move {
        let other = call.new_object("OtherItem", json!({"value": 2}));
        Ok(vec![call.new_object("Item", json!({})), other, Value::Null.into()])
    });
    let module = ["Query.item", "Mutation.item", "Admin.item"]
        .into_iter()
        .fold(module(ITEMS), |module, coordinate| module.field(coordinate, item(coordinate)));
    ["item", "requiredItem", "abstractItem", "unionItem"]
        .map(|field| format!("Subscription.{field}"))
        .into_iter()
        .fold(module, |module, coordinate| module.field(&coordinate, item(&coordinate).as_event()))
        .value("Item.value", json!(1))
        .field("Item.child", Resolver::new(|call| async move { Ok(call.new_object("Item", json!({}))) }))
        .field("Subscription.items", list.as_event())
        .field("Subscription.nullItem", Resolver::value(Value::Null).as_event())
        .field("Subscription.emptyItems", Resolver::value(json!([])).as_event())
        .field("Subscription.nullItems", Resolver::value(Value::Null).as_event())
        .engine()
}

#[tokio::test]
async fn defer_is_validated_before_anything_runs() {
    let calls = Arc::new(AtomicUsize::new(0));
    let runner = items(&calls);
    for (query, message) in [
        ("mutation { ... @defer { item { value } } }", "root mutation"),
        ("subscription { ... @defer(if: false) { item { value } } }", "root subscription"),
        ("mutation { admin { ... @defer { item { value } } } }", "mutation namespace type 'Admin'"),
        ("subscription { item { ... @defer { value } } }", "subscription"),
        ("query($l: String = \"x\") { item { ... @defer(label: $l) { value } } }", "static string"),
        ("{ item { ... @defer(label: \"same\") { value } ... @defer(label: \"same\") { value } } }", "unique"),
    ] {
        let result = runner.run(query).await;
        assert_invalid(&result, &[message]);
        assert!(result.errors[0].message.contains("@defer"), "{:?}", result.errors);
    }
    let query = "{ item { ... @defer(label: \"same\") { value } ... @defer(label: \"same\") { value } } missing }";
    assert_invalid(&runner.run(query).await, &["FieldUndefined@[missing]", "unique"]);
    let result = runner.run("{ item {").await;
    assert_eq!("InvalidSyntax", result.errors[0].error_type.as_str());
    assert_eq!((1, 0), (result.errors.len(), calls.load(Ordering::SeqCst)));
}

#[tokio::test]
async fn allowed_uses_of_defer() {
    let runner = items(&Arc::default());
    let item = json!({"item": {"value": 1}});
    for query in [
        "{ item { ... @defer(label: null) { value } ... @defer(label: \"\") { value } } }",
        "{ item { ...Details ...Details } } fragment Details on Item { ... @defer(label: \"details\") { value } }",
        "{ ...Root @defer } fragment Root on Query { item { value } }",
        "mutation { item { ... @defer { value } } }",
        "subscription { item { ... @defer(if: false) { value } } }",
        "subscription { item { value ... @defer @skip(if: true) { value } } }",
        "subscription { item { value child @include(if: false) { ... @defer { value } } } }",
    ] {
        runner.assert_data(query, item.clone()).await;
    }
    let query = "mutation { admin { item { ... @defer { value } } } }";
    runner.assert_data(query, json!({ "admin": item })).await;
}

/// The result has an error at each path, because `@defer` was enabled there.
#[track_caller]
fn assert_refused(result: &ExecutionResult, expected: Value, paths: &[&str]) {
    assert_eq!(expected, data(result));
    let mut actual = error_paths(result);
    actual.sort();
    assert_eq!(paths, actual);
    for error in &result.errors {
        assert!(error.message.contains("@defer") && error.message.contains("subscription"), "{error:?}");
        assert_eq!("DataFetchingException", error.error_type.as_str());
        assert!(!error.locations.as_ref().unwrap().is_empty());
    }
}

#[tokio::test]
async fn subscriptions_refuse_defer_that_a_variable_enables() {
    let calls = Arc::new(AtomicUsize::new(0));
    let runner = items(&calls);
    let details = "fragment Details on Item { value }";
    // With the data if `$on` is false.
    for (selections, expected) in [
        ("item { ... @defer(if: $on) { value } }", json!({"item": {"value": 1}})),
        ("item { ...Details @defer(if: $on) }", json!({"item": {"value": 1}})),
        ("item { value ...Details @defer @include(if: $on) }", json!({"item": {"value": 1}})),
        ("item { value ... @include(if: $on) { ...Details @defer } }", json!({"item": {"value": 1}})),
        // A fragment that was used before does not hide it.
        ("item { ...Details ...Details @defer(if: $on) }", json!({"item": {"value": 1}})),
        ("item { value } item { ... @defer(if: $on) { value } }", json!({"item": {"value": 1}})),
        ("abstractItem { value ... on Item @defer(if: $on) { value } }", json!({"abstractItem": {"value": 1}})),
        (
            "unionItem { ... on Valued { value } ... on Item @defer(if: $on) { value } }",
            json!({"unionItem": {"value": 1}}),
        ),
    ] {
        let field = expected.as_object().unwrap().keys().next().unwrap().clone();
        let query = format!("subscription($on: Boolean!) {{ {selections} }} {details}");
        let query = if selections.contains("...Details") { query } else { query.replace(details, "") };
        let result = runner.run_with(&query, json!({"on": false})).await;
        assert_eq!((expected, vec![]), (data(&result), errors(&result)), "{selections}");
        calls.store(0, Ordering::SeqCst);
        let result = runner.run_with(&query, json!({"on": true})).await;
        assert_refused(&result, json!({ field.as_str(): null }), &[&format!("/{field}")]);
        assert_eq!(1, calls.load(Ordering::SeqCst));
    }
    let query = format!("subscription($on: Boolean!) {{ item {{ ...Details ...Details @defer(if: $on) }} }} {details}");
    let result = runner.run_with(&query, json!({"on": true})).await;
    let location = result.errors[0].locations.as_ref().unwrap()[0].clone();
    assert_eq!((1, query.find("@defer").unwrap() as i32 + 1), (location.line, location.column));
}

#[tokio::test]
async fn refused_defer_only_fails_the_objects_that_have_it() {
    let runner = items(&Arc::default());
    let run = |selections: &str, fragment: &str| {
        let query = format!("subscription($on: Boolean! = true) {{ {selections} }} {fragment}");
        let runner = runner.clone();
        async move { runner.run(&query).await }
    };
    let aliases = "renamed: item { value plain: child { value } other: child { ... @defer(if: $on) { value } } }";
    let expected = json!({"renamed": {"value": 1, "plain": {"value": 1}, "other": null}});
    assert_refused(&run(aliases, "").await, expected, &["/renamed/other"]);
    let required = run("requiredItem { ... @defer(if: $on) { value } }", "").await;
    assert_refused(&required, Value::Null, &["/requiredItem"]);

    let one_type = run("items { value ... on Item @defer(if: $on) { value } }", "").await;
    assert_refused(&one_type, json!({"items": [null, {"value": 2}, null]}), &["/items[0]"]);
    let fragment = "fragment Details on Valued { ... @defer(if: $on) { value } }";
    let all_types = run("items { ... on Item { ...Details } ...Details }", fragment).await;
    assert_refused(&all_types, json!({"items": [null, null, null]}), &["/items[0]", "/items[1]"]);

    for (selections, expected) in [
        ("nullItem { ... @defer(if: $on) { value } }", json!({"nullItem": null})),
        ("emptyItems { ... @defer(if: $on) { value } }", json!({"emptyItems": []})),
        ("nullItems { ... @defer(if: $on) { value } }", json!({"nullItems": null})),
        // The object has another type.
        ("abstractItem { value ... on OtherItem @defer(if: $on) { value } }", json!({"abstractItem": {"value": 1}})),
    ] {
        let result = run(selections, "").await;
        assert_eq!((expected, vec![]), (data(&result), errors(&result)));
    }
}
