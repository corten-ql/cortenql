//! What a mutation changed is seen by everything after it in the same request. Nothing is after a failure that makes the
//! answer null.
use std::sync::atomic::{AtomicI64, Ordering};
use std::sync::{Arc, Mutex};

use cortenql_errors::throwable::Throwable;
use serde_json::{json, Value};

use super::harness::*;
use crate::api::engine_object_data::EngineObjectData;
use crate::api::error_reporter::Metadata;
use crate::api::resolver_error_builder::NoopResolverErrorBuilder;
use crate::runtime::resolvers::exception_handler::CortenQLDataFetcherExceptionHandler;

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

/// Runs mutations that write down that they ran. Gives the data, the paths of the errors, the mutations that ran and
/// what was reported.
async fn run_mutations(query: &str, in_parts: bool) -> (Value, Vec<String>, Vec<String>, Vec<String>) {
    let fields = "ok: Int! no: Int! fails: Int! late: Int! denied: Int! maybe: Int
        items: [Int!]! box: Box strictBox: Box!";
    let sdl = format!(
        "extend type Mutation {{ {fields} admin: Admin }}
        type Admin @namespaceType {{ {fields} }} type Box {{ value: Int! other: Int }}"
    );
    let (ran, reported) = (Arc::new(Mutex::new(Vec::new())), Arc::new(Mutex::new(Vec::new())));
    let reports = reported.clone();
    let report = move |error: &Throwable, _: &str, _: &Metadata| reports.lock().unwrap().push(error.to_string());
    let handler = CortenQLDataFetcherExceptionHandler {
        error_reporter: Arc::new(report),
        error_builder: Arc::new(NoopResolverErrorBuilder),
    };
    let mut module = module(&sdl).config(|config| config.data_fetcher_exception_handler = Arc::new(handler));
    for type_name in ["Mutation", "Admin"] {
        for name in ["ok", "no", "fails", "late", "denied", "maybe", "items", "box", "strictBox"] {
            let ran = ran.clone();
            let resolver = Resolver::new(move |call| {
                ran.lock().unwrap().push(name.to_owned());
                async move {
                    Ok(match name {
                        "no" => Value::Null.into(),
                        "items" => json!([1, null]).into(),
                        "box" | "strictBox" => call.new_object("Box", json!({ "value": null, "other": 1 })),
                        "late" => {
                            tokio::time::sleep(std::time::Duration::from_millis(5)).await;
                            return Err(failure("too late"));
                        }
                        "fails" | "maybe" => return Err(failure("it broke")),
                        _ => json!(1).into(),
                    })
                }
            });
            module = module.field(&format!("{type_name}.{name}"), resolver);
        }
        module = module.checker(&format!("{type_name}.denied"), Checker::denying("no access"));
    }
    let engine = module.engine();
    let result = match in_parts {
        true => engine.run_incrementally(query, json!({})).await.result().clone(),
        false => engine.run(query).await,
    };
    let (ran, reported) = (ran.lock().unwrap().clone(), reported.lock().unwrap().clone());
    (data(&result), error_paths(&result), ran, reported)
}

#[tokio::test]
async fn no_mutation_runs_after_a_failure_that_makes_the_answer_null() {
    for (first, path) in [
        ("no", "/no"),
        ("fails", "/fails"),
        ("late", "/late"),
        ("denied", "/denied"),
        ("items", "/items[1]"),
        ("strictBox { value }", "/strictBox/value"),
        ("strictBox { value ... @defer { other } }", "/strictBox/value"),
    ] {
        let name = first.split(' ').next().unwrap();
        let ran = if name == "denied" { vec!["ok"] } else { vec!["ok", name] };
        let is_failure = ["fails", "late", "denied"].contains(&name);
        for in_parts in [false, true] {
            let query = format!("mutation {{ ok {first} box {{ value }} admin {{ ok }} again: ok }}");
            let (data, errors, calls, reports) = run_mutations(&query, in_parts).await;
            assert_eq!((Value::Null, vec![path.to_owned()]), (data, errors), "{query}");
            assert_eq!(ran, calls, "{query}");
            assert_eq!(usize::from(is_failure), reports.len(), "{query}: {reports:?}");
            // The same for the mutations of a group, which are then null together.
            let query = format!("mutation {{ admin {{ ok {first} again: ok }} box {{ other }} }}");
            let (data, errors, calls, _) = run_mutations(&query, in_parts).await;
            let expected = json!({ "admin": null, "box": { "other": 1 } });
            assert_eq!((expected, vec![format!("/admin{path}")]), (data, errors), "{query}");
            assert_eq!([&ran[..], &["box"]].concat(), calls, "{query}");
        }
    }
}

/// A resolver that runs mutations reads each of them, so it also learns which ones did not run.
#[tokio::test]
async fn no_mutation_of_a_resolver_runs_after_such_a_failure() {
    let sdl = "extend type Mutation { run(all: String!): String fails: Int! maybe: Int box: Box! hidden: Any! kind: Kind! ok: Int }
        type Box { value: Int! } interface Any { value: Int } type Hidden implements Any { value: Int } enum Kind { SHOWN HIDDEN }";
    let scoped = schema(&sdl.replace("type Hidden implements Any { value: Int }", "").replace(" HIDDEN", ""));
    for (all, ran, last) in [
        ("fails ok", vec!["fails"], "The field was not executed, because a field before it failed"),
        ("box { value } ok", vec!["box"], "The field was not executed, because a field before it failed"),
        ("maybe ok", vec!["maybe", "ok"], "1"),
        // The client does not have the type or the value of the enum, but the resolver does.
        ("hidden { value } ok", vec!["hidden", "ok"], "1"),
        ("kind ok", vec!["kind", "ok"], "1"),
    ] {
        let calls = Arc::new(Mutex::new(Vec::new()));
        let mut module = module(sdl).field(
            "Mutation.run",
            Resolver::new(|call| async move {
                let result = call.run_mutation(call.args.text("all")?.as_str(), json!({})).await?;
                Ok(json!(result.int("ok").map_or_else(|error| error.to_string(), |value| value.to_string())))
            }),
        );
        for name in ["fails", "maybe", "box", "hidden", "kind", "ok"] {
            let calls = calls.clone();
            let resolver = Resolver::new(move |call| {
                calls.lock().unwrap().push(name);
                std::future::ready(match name {
                    "box" => Ok(call.new_object("Box", json!({ "value": null }))),
                    "hidden" => Ok(call.new_object("Hidden", json!({ "value": 1 }))),
                    "kind" => Ok(json!("HIDDEN").into()),
                    "ok" => Ok(json!(1).into()),
                    _ => Err(failure("it broke")),
                })
            });
            module = module.field(&format!("Mutation.{name}"), resolver);
        }
        let engine = module.engine_for(scoped.clone());
        // What the client chooses for its own answer changes nothing.
        for directive in ["", "@experimental_disableErrorPropagation"] {
            let result = engine.run(&format!("mutation {directive} {{ run(all: \"{all}\") }}")).await;
            let run = data(&result)["run"].as_str().map(str::to_owned).unwrap_or_default();
            assert!(run.ends_with(last), "{all} {directive}: {run} {:?}", errors(&result));
            assert_eq!(ran, std::mem::take(&mut *calls.lock().unwrap()), "{all} {directive}");
        }
    }
}

/// Its arguments are not even looked at, as if it was not there.
#[tokio::test]
async fn a_skipped_mutation_with_invalid_arguments_has_no_error() {
    let sdl = "extend type Mutation { fails: Int! late: Int! maybe: Int set(value: Int! = 1): Int ok: Int }";
    let failing = |delay| {
        Resolver::new(move |_| async move {
            tokio::time::sleep(std::time::Duration::from_millis(delay)).await;
            Err::<Value, _>(failure("it broke"))
        })
    };
    let one = || Resolver::new(|_| async { Ok(json!(1)) });
    let module = module(sdl).field("Mutation.fails", failing(0)).field("Mutation.late", failing(5));
    let module = module.field("Mutation.maybe", failing(5)).field("Mutation.set", one()).field("Mutation.ok", one());
    let engine = module.engine();
    for (first, expected, errors) in [
        ("fails", Value::Null, vec!["/fails"]),
        ("late", Value::Null, vec!["/late"]),
        ("maybe", json!({ "maybe": null, "set": null, "ok": 1 }), vec!["/maybe", "/set"]),
    ] {
        let query = format!("mutation($none: Int) {{ {first} set(value: $none) ok }}");
        let result = engine.run_with(&query, json!({ "none": null })).await;
        assert_eq!((expected, errors), (data(&result), as_text(&error_paths(&result))), "{query}");
    }
}

#[tokio::test]
async fn the_next_mutation_runs_after_a_failure_that_the_schema_allows() {
    let (data, errors, calls, _) = run_mutations("mutation { maybe box { value } ok }", false).await;
    assert_eq!(json!({ "maybe": null, "box": null, "ok": 1 }), data);
    assert_eq!((vec!["/box/value", "/maybe"], vec!["maybe", "box", "ok"]), (as_text(&errors), as_text(&calls)));
    // The client asked to keep the rest of the answer.
    let query = "mutation @experimental_disableErrorPropagation { fails no ok }";
    let (data, _, calls, _) = run_mutations(query, false).await;
    assert_eq!(json!({ "fails": null, "no": null, "ok": 1 }), data);
    assert_eq!(vec!["fails", "no", "ok"], calls);
}
fn as_text(values: &[String]) -> Vec<&str> {
    values.iter().map(String::as_str).collect()
}

/// A client decides how many there are. When each was nested in the one before it, 600 overflowed the stack here.
#[tokio::test]
async fn thousands_of_mutations_run_one_after_the_other() {
    let like = || {
        Resolver::new(|_| async {
            tokio::task::yield_now().await;
            Ok(json!(1))
        })
    };
    let sdl = "extend type Query { empty: Int } extend type Mutation { like: Int admin: Admin }
        type Admin @namespaceType { like: Int }";
    let runner = module(sdl).field("Mutation.like", like()).field("Admin.like", like()).any_query_size().engine();
    let likes: String = (0..3_000).map(|index| format!("a{index}: like ")).collect();
    for query in [format!("mutation {{ {likes} }}"), format!("mutation {{ admin {{ {likes} }} }}")] {
        let result = runner.run(&query).await;
        assert_eq!(Vec::<String>::new(), errors(&result));
        let data = data(&result);
        assert_eq!(1, data.get("admin").unwrap_or(&data)["a2999"]);
    }
}
