//! Kotlin: `BatchNodeResolverContract`, and the batch test of `NodeDataLoaderContract`.
//!
//! The engine has one node loader for the whole request, and a selective resolver is not called
//! again for selections that an earlier call covers. Upstream disables the tests for which that
//! matters, as "Engine1". Those with a predictable result are here, with that result.
use std::collections::{BTreeMap, BTreeSet};
use std::sync::atomic::{AtomicI64, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use futures_util::future::{join, join_all};
use serde_json::{json, Map, Value};
use tokio::sync::{Barrier, Notify};

use super::harness::*;
use crate::api::batch_execution_context::invocation_context_for;
use crate::api::engine_object_data::EngineObjectData;
use crate::api::node_resolver_executor::{NodeResults, NodeSelector};

const PRODUCTS: &str = "extend type Query { product(id: ID!, key: Int): Product healthy: String }
    type Product implements Node { id: ID! value: Int title: String expensive: String notes: String }";

type Batches = Arc<Mutex<Vec<Vec<String>>>>;
fn record(batches: &Batches, selectors: &[NodeSelector]) {
    batches.lock().unwrap().push(selectors.iter().map(|selector| selector.id.clone()).collect());
}

/// `Query.product` refers to the product with the ID in its arguments.
fn products(sdl: &str, resolver: NodeResolver) -> Module {
    let product = Resolver::new(|call| async move { Ok(call.node("Product", &call.args.text("id")?)) });
    module(sdl).field("Query.product", product).node("Product", resolver)
}
fn product(context: &Context, fields: Value) -> Arc<dyn EngineObjectData> {
    object(context.full_schema(), "Product", fields)
}

const BAZ: &str = "extend type Query { baz: Baz bazList: [Baz!]! } type Baz implements Node { id: ID! x: Int }";
fn baz_list(resolver: NodeResolver) -> Runner {
    let list = |call: Call| async move { Ok(["1", "2", "3"].map(|id| call.node("Baz", id)).to_vec()) };
    module(BAZ).field("Query.bazList", Resolver::new(list)).node("Baz", resolver).engine()
}

#[tokio::test]
async fn nodes_of_a_list_are_one_batch() {
    let scopes = Arc::new(Mutex::new(Vec::new()));
    let seen = scopes.clone();
    let runner = baz_list(NodeResolver::batch(move |selectors, context| {
        let scope = context.field_scope();
        seen.lock().unwrap().push((scope.fragments.len(), scope.variables.len()));
        let size = selectors.len();
        async move {
            each(selectors, |selector| {
                Ok(object(context.full_schema(), "Baz", json!({"id": selector.id, "x": size})) as _)
            })
        }
    }));
    let query = "query($yes: Boolean!) { bazList { ...Fields @include(if: $yes) } } fragment Fields on Baz { id x }";
    let result = runner.run_with(query, json!({"yes": true})).await;
    let expected = json!({"bazList": [{"id": "1", "x": 3}, {"id": "2", "x": 3}, {"id": "3", "x": 3}]});
    assert_eq!((expected, Vec::new()), (data(&result), errors(&result)));
    assert_eq!(vec![(0, 0)], *scopes.lock().unwrap(), "a batch must not have the scope of one node");
}

/// Each node reads its successor with a query of its own, and the last one the first.
#[tokio::test]
async fn nodes_that_wait_for_each_other_fail() {
    let sdl = "extend type Query { baz(id: ID!): Baz } type Baz implements Node { id: ID! x: Int }";
    let node = || Resolver::new(|call| async move { Ok(call.node("Baz", &call.args.text("id")?)) });
    for length in [1, 2, 3] {
        let resolver = NodeResolver::batch(move |selectors, context| async move {
            let next = selectors[0].id.parse::<i32>().unwrap() % length + 1;
            let query = format!("baz(id: {next}) {{ x }}");
            let selections = context.engine_selection_set_factory().from_text("Query", &query, Default::default())?;
            let data = context.resolve_selection_set(&selections, Default::default()).await?;
            child(&data, "baz")?.int("x")?;
            each(selectors, |_| Ok(object(context.full_schema(), "Baz", json!({ "x": 1 })) as _))
        });
        let runner = module(sdl).field("Query.baz", node()).node("Baz", resolver).engine();
        let result = tokio::time::timeout(std::time::Duration::from_secs(10), runner.run("{ baz(id: 1) { x } }")).await;
        let errors = errors(&result.expect("the nodes wait forever"));
        assert!(errors[0].contains("The Baz with the ID 1 cannot be loaded here"), "{errors:?}");
    }
}

/// The first node reads the second one, which is in the same batch if somebody else asks for it.
#[tokio::test]
async fn a_node_can_need_another_one_of_its_batch() {
    let sdl = "extend type Query { baz(id: ID!): Baz } type Baz implements Node { id: ID! x: Int }";
    let resolver = NodeResolver::batch(|selectors, context| async move {
        let mut of_second = 0;
        if selectors.iter().any(|selector| selector.id == "1") {
            let selections =
                context.engine_selection_set_factory().from_text("Query", "baz(id: 2) { x }", Default::default())?;
            let data = context.resolve_selection_set(&selections, Default::default()).await?;
            of_second = child(&data, "baz")?.int("x")?;
        }
        each(selectors, |selector| {
            let x = if selector.id == "1" { of_second + 1 } else { 20 };
            Ok(object(context.full_schema(), "Baz", json!({ "x": x })) as _)
        })
    });
    let baz = Resolver::new(|call| async move { Ok(call.node("Baz", &call.args.text("id")?)) });
    let runner = module(sdl).field("Query.baz", baz).node("Baz", resolver).engine();
    runner.assert_data("{ a: baz(id: 1) { x } }", json!({"a": {"x": 21}})).await;
    let both = json!({"a": {"x": 21}, "b": {"x": 20}});
    runner.assert_data("{ a: baz(id: 1) { x } b: baz(id: 2) { x } }", both).await;
}

#[tokio::test]
async fn a_failing_batch_fails_every_node() {
    let runner = baz_list(NodeResolver::batch(|_, _| async { Err(failure("baz fail")) }));
    let result = runner.run("{ bazList { x } }").await;
    assert_eq!(Value::Null, data(&result));
    assert_eq!(vec!["/bazList[0]", "/bazList[1]", "/bazList[2]"], error_paths(&result));
    for error in &result.errors {
        assert!(error.message.contains("baz fail"));
        assert_eq!("DataFetchingException", error.error_type.as_str());
    }
}

#[tokio::test]
async fn a_node_of_a_batch_can_fail_alone() {
    let runner = baz_list(NodeResolver::batch(|selectors, context| async move {
        each(selectors, |selector| match selector.id.as_str() {
            "2" => Err(failure("Odd idx for ID: 2")),
            id => Ok(object(context.full_schema(), "Baz", json!({"id": id})) as _),
        })
    }));
    let result = runner.run("{ bazList { id } }").await;
    assert_eq!((Value::Null, vec!["/bazList[1]".to_owned()]), (data(&result), error_paths(&result)));
    assert!(errors(&result)[0].contains("Odd idx for ID: 2"));
}

#[tokio::test]
async fn repeated_references_reuse_the_result_of_the_batch() {
    let batches = Batches::default();
    let seen = batches.clone();
    let resolver = NodeResolver::batch(move |selectors, context| {
        record(&seen, &selectors);
        async move { each(selectors, |_| Ok(product(&context, json!({"title": "shared"})))) }
    });
    let query = r#"{ first: product(id: "same", key: 1) { title } second: product(id: "same", key: 2) { title } }"#;
    let expected = json!({"first": {"title": "shared"}, "second": {"title": "shared"}});
    products(PRODUCTS, resolver).engine().assert_data(query, expected).await;
    assert_eq!(vec![vec!["same"]], *batches.lock().unwrap());
}

#[tokio::test]
async fn failures_in_a_batch_leave_other_fields_alone() {
    for whole_batch in [false, true] {
        let batches = Batches::default();
        let seen = batches.clone();
        let resolver = NodeResolver::batch(move |mut selectors, context| {
            record(&seen, &selectors);
            selectors.reverse();
            async move {
                if whole_batch {
                    return Err(failure("node 2 failed"));
                }
                each(selectors, |selector| match selector.id.parse::<i64>().unwrap() {
                    2 => Err(failure("node 2 failed")),
                    id => Ok(product(&context, json!({"value": id * 10}))),
                })
            }
        });
        let runner = products(PRODUCTS, resolver).value("Query.healthy", json!("healthy")).engine();
        let query = r#"{
            first: product(id: "1") { value } middle: product(id: "2") { value } last: product(id: "3") { value }
            healthy
        }"#;
        let result = runner.run(query).await;
        let (expected, paths) = match whole_batch {
            true => {
                let data = json!({"first": null, "middle": null, "last": null, "healthy": "healthy"});
                (data, vec!["/first", "/middle", "/last"])
            }
            false => {
                let (first, last) = (json!({"value": 10}), json!({"value": 30}));
                (json!({"first": first, "middle": null, "last": last, "healthy": "healthy"}), vec!["/middle"])
            }
        };
        assert_eq!((expected, paths.len()), (data(&result), result.errors.len()));
        let found: BTreeSet<_> = error_paths(&result).into_iter().collect();
        assert_eq!(paths.into_iter().map(str::to_owned).collect::<BTreeSet<_>>(), found);
        assert!(result.errors.iter().all(|error| error.message.contains("node 2 failed")));
        assert!(batches.lock().unwrap().iter().any(|batch| batch.len() == 3));
    }
}

/// The price of a product, from the context that the node came from.
async fn price(context: &Context, id: &str) -> Outcome<i64> {
    let selections = format!(r#"product(id: "{id}") {{ value }}"#);
    child(&execute_selections(context, "Query", &selections, json!({})).await?, "product")?.int("value")
}

#[tokio::test]
async fn nodes_of_a_batch_run_queries_of_their_own() {
    let batches = Batches::default();
    let handles = Arc::new(Mutex::new(Vec::new()));
    let (seen, seen_handles) = (batches.clone(), handles.clone());
    let resolver = NodeResolver::batch(move |selectors, context| {
        record(&seen, &selectors);
        let handles = seen_handles.clone();
        async move {
            let values = join_all(selectors.iter().map(async |selector| {
                let own = invocation_context_for(&context, selector)?;
                let component = match selector.id.as_str() {
                    "compass" => return Ok(18),
                    "lantern" => return Ok(32),
                    "trail-kit" => "compass",
                    _ => "lantern",
                };
                handles.lock().unwrap().push(own.execution_handle().unwrap());
                Ok(price(&own, component).await? + 5)
            }));
            let data = |value: Outcome<i64>| Ok(product(&context, json!({"value": value?})));
            let values: Vec<_> = values.await.into_iter().map(data).collect();
            Ok(selectors.into_iter().zip(values).collect())
        }
    });
    let query = r#"{ trail: product(id: "trail-kit") { value } camp: product(id: "camp-kit") { value } }"#;
    let expected = json!({"trail": {"value": 23}, "camp": {"value": 37}});
    products(PRODUCTS, resolver).engine().assert_data(query, expected).await;
    let batches = batches.lock().unwrap();
    let mut all: Vec<_> = batches.iter().flatten().map(String::as_str).collect();
    all.sort();
    assert_eq!(vec!["camp-kit", "compass", "lantern", "trail-kit"], all);
    assert!(batches.iter().any(|batch| batch == &["trail-kit", "camp-kit"]), "{batches:?}");
    let handles = handles.lock().unwrap();
    assert!(!Arc::ptr_eq(&handles[0], &handles[1]), "nodes must not share an execution handle");
}

#[tokio::test]
async fn nodes_are_read_again_after_a_mutation() {
    let sdl = "extend type Query { product: Product, versions: [Int] }
        extend type Mutation { setVersion(value: Int!): Product }
        type Product implements Node { id: ID!, version: Int }";
    for selective in [false, true] {
        let version = Arc::new(AtomicI64::new(1));
        let (read, write) = (version.clone(), version);
        let mut resolver = NodeResolver::batch(move |selectors, context| {
            let version = read.load(Ordering::SeqCst);
            async move { each(selectors, |_| Ok(product(&context, json!({"version": version})))) }
        });
        if selective {
            resolver = resolver.selective();
        }
        let set_version = Resolver::new(move |call| {
            write.store(call.args.int("value").unwrap(), Ordering::SeqCst);
            async move { Ok(call.node("Product", "same")) }
        });
        let versions = Resolver::new(|call| async move {
            let query = "product { version }";
            let before = child(&call.run_query(query, json!({})).await?, "product")?.int("version")?;
            let mutation = call.run_mutation("setVersion(value: 2) { version }", json!({})).await?;
            let written = child(&mutation, "setVersion")?.int("version")?;
            let after = child(&call.run_query(query, json!({})).await?, "product")?.int("version")?;
            Ok(json!([before, written, after]))
        });
        let runner = module(sdl)
            .field("Query.product", Resolver::new(|call| async move { Ok(call.node("Product", "same")) }))
            .field("Mutation.setVersion", set_version)
            .field("Query.versions", versions)
            .node("Product", resolver)
            .engine();
        runner.assert_data("{ versions }", json!({"versions": [1, 2, 2]})).await;
    }
}

/// The node leaves the title to the field resolver if it is asked for notes. A later reference with
/// fewer selections gets the same data, so its title also comes from the field resolver.
#[tokio::test]
async fn fewer_selections_reuse_an_earlier_result() {
    let sdl = "extend type Query { product(id: ID!, wait: Boolean = false): Product }
        type Product implements Node { id: ID!, value: Int, notes: String, title: String }";
    let fallback_reached = Arc::new(Notify::new());
    let reached = fallback_reached.clone();
    let product_field = Resolver::new(move |call| {
        let reached = reached.clone();
        async move {
            if call.args.json("wait")? == json!(true) {
                reached.notified().await;
            }
            Ok(call.node("Product", &call.args.text("id")?))
        }
    });
    let title = Resolver::new(move |_| {
        fallback_reached.notify_one();
        async { Ok(json!("Uncatalogued")) }
    });
    let batches = Batches::default();
    let seen = batches.clone();
    let nodes = NodeResolver::batch(move |selectors, context| {
        record(&seen, &selectors);
        async move {
            each(selectors, |selector| {
                let fields: BTreeSet<_> =
                    selector.selections.selections().into_iter().map(|selection| selection.field_name).collect();
                let mut data = Map::new();
                for (name, value) in [("value", json!(48)), ("notes", json!("Waterproof")), ("title", json!("Map"))] {
                    if fields.contains(name) && !(name == "title" && fields.contains("notes")) {
                        data.insert(name.into(), value);
                    }
                }
                Ok(product(&context, data.into()))
            })
        }
    });
    let runner = module(sdl)
        .field("Query.product", product_field)
        .field("Product.title", title)
        .node("Product", nodes.selective())
        .engine();
    let query = r#"{
        wide: product(id: "map") { value notes title }
        narrow: product(id: "map", wait: true) { value title }
        other: product(id: "compass") { value }
    }"#;
    let expected = json!({
        "wide": {"value": 48, "notes": "Waterproof", "title": "Uncatalogued"},
        "narrow": {"value": 48, "title": "Uncatalogued"},
        "other": {"value": 48},
    });
    runner.assert_data(query, expected).await;
    assert_eq!(vec!["map", "compass"], batches.lock().unwrap()[0]);
}

#[tokio::test]
async fn excluded_selections_do_not_make_another_request_of_a_selective_node() {
    let resolver = NodeResolver::batch(|selectors, context| async move {
        each(selectors, |selector| {
            let skipped = selector.selections.conditionally_excluded_result_keys().contains("notes");
            Ok(product(&context, json!({"title": if skipped { "notes skipped" } else { "notes absent" }})))
        })
    });
    let query = r#"{
        absent: product(id: "same", key: 1) { title }
        skipped: product(id: "same", key: 2) { title notes @skip(if: true) }
    }"#;
    let expected = json!({"absent": {"title": "notes absent"}, "skipped": {"title": "notes absent"}});
    products(PRODUCTS, resolver.selective()).engine().assert_data(query, expected).await;
}

/// One item reads a node, whose value comes from the same field with another argument.
#[tokio::test]
async fn a_field_can_read_a_node_that_depends_on_the_same_field() {
    let sdl = "extend type Query { direct: Int product: Product value(source: ValueSource!): Int ready: Boolean }
        enum ValueSource { READ_NODE RETURN_CONSTANT }
        type Product implements Node { id: ID!, value: Int }";
    async fn read_node(context: &Context) -> Outcome<i64> {
        child(&execute_selections(context, "Query", "product { value }", json!({})).await?, "product")?.int("value")
    }
    let both_ready = Arc::new(Barrier::new(2));
    let ready_calls = Arc::new(AtomicUsize::new(0));
    let ready = Resolver::new(move |_| {
        let both_ready = both_ready.clone();
        let call = ready_calls.fetch_add(1, Ordering::SeqCst);
        async move {
            if call < 2 {
                both_ready.wait().await;
            }
            Ok(json!(true))
        }
    });
    let value = Resolver::batch(|selectors, context| async move {
        let values =
            join_all(selectors.iter().map(async |selector| match selector.arguments.text("source")?.as_str() {
                "READ_NODE" => read_node(&invocation_context_for(&context, &**selector)?).await,
                _ => Ok(47),
            }));
        let values: Vec<_> = values.await.into_iter().map(|value| Ok(json!(value?).into())).collect();
        Ok(selectors.into_iter().zip(values).collect())
    });
    let nodes = NodeResolver::batch(|selectors, context| async move {
        let mut results = NodeResults::default();
        for selector in selectors {
            let own = invocation_context_for(&context, &selector)?;
            let value = execute_selections(&own, "Query", "value(source: RETURN_CONSTANT)", json!({})).await?;
            results.insert(selector, Ok(product(&context, json!({"value": value.json("value")?}))));
        }
        Ok(results)
    });
    let runner = module(sdl)
        .field("Query.direct", Resolver::new(|call| async move { Ok(json!(read_node(&call.context).await?)) }))
        .field("Query.product", Resolver::new(|call| async move { Ok(call.node("Product", "p1")) }))
        .field("Query.ready", ready)
        .field("Query.value", value.query(required("Query", "ready")))
        .node("Product", nodes)
        .engine();
    runner.assert_data("{ direct batched: value(source: READ_NODE) }", json!({"direct": 47, "batched": 47})).await;
}

#[tokio::test]
async fn requests_do_not_share_batches() {
    let both_requests = Arc::new(Barrier::new(2));
    let calls = Arc::new(Mutex::new(BTreeMap::new()));
    let seen = calls.clone();
    let resolver = NodeResolver::batch(move |selectors, context| {
        let (both_requests, seen) = (both_requests.clone(), seen.clone());
        async move {
            let request = |selector: &NodeSelector| {
                let own = invocation_context_for(&context, selector)?;
                Ok::<_, cortenql_errors::throwable::Throwable>(
                    *own.request_context().unwrap().downcast_ref::<&'static str>().unwrap(),
                )
            };
            let requests: BTreeSet<_> = selectors.iter().map(&request).collect::<Result<_, _>>()?;
            assert_eq!(1, requests.len(), "a batch has nodes of one request");
            seen.lock().unwrap().insert(*requests.first().unwrap(), selectors.len());
            both_requests.wait().await;
            each(selectors, |selector| {
                Ok(product(&context, json!({"title": format!("{}-{}", request(selector)?, selector.id)})))
            })
        }
    });
    let runner = products(PRODUCTS, resolver).engine();
    let query = r#"{ one: product(id: "1") { title } two: product(id: "2") { title } }"#;
    let (a, b) = join(runner.run_for(query, "A"), runner.run_for(query, "B")).await;
    assert_eq!(json!({"one": {"title": "A-1"}, "two": {"title": "A-2"}}), data(&a));
    assert_eq!(json!({"one": {"title": "B-1"}, "two": {"title": "B-2"}}), data(&b));
    assert_eq!(BTreeMap::from([("A", 2), ("B", 2)]), *calls.lock().unwrap());
}
